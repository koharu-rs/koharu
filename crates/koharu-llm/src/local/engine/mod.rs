//! The thread that owns a loaded model: one llama.cpp context whose
//! sequences decode together, after llama.cpp's `parallel` example
//! (https://github.com/ggml-org/llama.cpp/blob/7aca0d2ea8d92b56911233b822db01f9fbb1ae50/examples/parallel/parallel.cpp#L264-L476).
//! A sequence keeps what it decoded after its request ends, and a new request
//! reuses the longest common prefix any sequence holds, as llama-server picks a
//! slot (`get_available_slot`, tools/server/server-context.cpp at b12143). A
//! recurrent or hybrid model's state can't be cut back to that prefix, nor a
//! sliding window to one it has moved past, so their sequences keep a checkpoint
//! of that state just short of each prompt's end, and go back to it, as
//! llama-server's context checkpoints do.

mod load;
mod picker;
mod reuse;

use std::{
    collections::VecDeque,
    fmt,
    ops::{Deref, DerefMut},
    path::PathBuf,
    sync::mpsc::{Receiver, SyncSender},
};

use anyhow::{Context, Result, bail, ensure};
use koharu_llama::{
    context::LlamaContext,
    llama_batch::LlamaBatch,
    model::LlamaModel,
    mtmd::{MtmdBitmap, MtmdContext, MtmdInputChunks, MtmdInputText, mtmd_default_marker},
    speculative::MtpSpeculative,
    token::LlamaToken,
};
use koharu_runtime::{Device, Library, Turn};
use llguidance::ParserFactory;
use rig_core::error::{ErrorKind, ErrorReport, ProviderError};
use tokio::sync::mpsc::UnboundedSender;

use super::{Sampling, Size, markup::Markers, template::Template};
use picker::Picker;
use reuse::Checkpoint;

pub(super) struct Files {
    pub(super) model: PathBuf,
    pub(super) projector: Option<PathBuf>,
    pub(super) device: &'static Device,
    /// The chat template to use in place of the model's own.
    pub(super) template: Option<&'static str>,
}

/// One request: its prompt as the chat template rendered it, with a media
/// marker where each image goes, and where its reply goes.
pub(super) struct Job {
    pub(super) prompt: String,
    pub(super) images: Vec<Vec<u8>>,
    pub(super) sampling: Sampling,
    pub(super) schema: Option<String>,
    /// The reasoning the reply may write before `schema` holds it.
    pub(super) answer_after: Option<Markers>,
    pub(super) frames: UnboundedSender<Result<Step, ProviderError>>,
}

/// One step of a reply.
#[derive(Clone, Debug)]
pub(super) enum Step {
    Text(String),
    /// The reply ended: at an end-of-generation token, or cut off, at its
    /// token limit or the end of its sequence's context, or once it kept
    /// repeating itself.
    End {
        length: bool,
        prompt_tokens: u64,
        output_tokens: u64,
    },
}

/// What a loaded model tells the wire.
pub(super) struct Loaded {
    pub(super) template: Template,
    pub(super) vision: bool,
    /// The most tokens each request can hold.
    pub(super) context: u32,
}

/// A prompt longer than its sequence's context, which rig reads as a request
/// the model refused for its length.
#[derive(Debug)]
struct TooLong(String);

impl fmt::Display for TooLong {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for TooLong {}

/// Loads the model and serves `queue` until every sender is gone; `ready`
/// gets the load's result first.
pub(super) fn serve(
    files: Files,
    size: Size,
    ready: SyncSender<Result<Loaded>>,
    queue: Receiver<Job>,
) {
    let turn = Turn::take(Library::Ggml);
    let (model, size) = match load::model(&files, size) {
        Ok(loaded) => loaded,
        Err(error) => return drop(ready.send(Err(error))),
    };
    let started = Template::new(&model, files.template)
        .and_then(|template| Ok((template, Engine::new(&model, &files, size)?)));
    let (template, engine) = match started {
        Ok(started) => started,
        Err(error) => return drop(ready.send(Err(error))),
    };
    let loaded = Loaded {
        template,
        vision: engine.mtmd.is_some(),
        context: engine.size.context,
    };
    drop(turn);
    if ready.send(Ok(loaded)).is_ok() {
        engine.run(&queue);
    }
}

struct Engine<'m> {
    model: &'m LlamaModel,
    context: Decoder<'m>,
    mtmd: Option<MtmdContext>,
    size: Size,
    batch: LlamaBatch<'static>,
    n_batch: usize,
    grammars: Option<ParserFactory>,
    /// What each sequence holds from position 0: its tokens up to its first
    /// image, which they stop being a record of.
    held: Vec<Vec<LlamaToken>>,
    /// Whether the model's state is recurrent, in whole or in part.
    recurrent: bool,
    /// How many positions the model's sliding window sees; 0 without one.
    window: u32,
    /// Each sequence's recurrent state and sliding window after its first `at`
    /// held tokens.
    checkpoints: Vec<Option<Checkpoint>>,
}

/// The context the sequences decode in, which the drafter of the model's
/// multi-token-prediction layers owns when it has them.
enum Decoder<'m> {
    Plain(LlamaContext<'m>),
    Drafted(Box<MtpSpeculative<'m>>),
}

impl<'m> Deref for Decoder<'m> {
    type Target = LlamaContext<'m>;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Plain(context) => context,
            Self::Drafted(drafter) => drafter.target_context(),
        }
    }
}

impl DerefMut for Decoder<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::Plain(context) => context,
            Self::Drafted(drafter) => drafter.target_context_mut(),
        }
    }
}

impl Decoder<'_> {
    /// Decodes `batch` of sequence 0's tokens, and brings the drafter up to
    /// it, as llama-server processes every batch it decodes
    /// (tools/server/server-context.cpp at b12914).
    fn decode(&mut self, batch: &mut LlamaBatch) -> Result<()> {
        self.deref_mut().decode(batch)?;
        if let Self::Drafted(drafter) = self {
            drafter.process(batch)?;
        }
        Ok(())
    }

    /// Cuts sequence `id` back in the target's cache and the drafter's, which
    /// keeps its own for one NextN layer, as llama-server's slot memory cuts
    /// both (`common_memory`, common/common.cpp at b12914); answers whether
    /// both could be.
    fn clear_kv_cache_seq(
        &mut self,
        id: Option<u32>,
        from: Option<u32>,
        to: Option<u32>,
    ) -> Result<bool> {
        let target = self.deref_mut().clear_kv_cache_seq(id, from, to)?;
        let draft = match self {
            Self::Plain(_) => true,
            Self::Drafted(drafter) => drafter
                .draft_context_mut()
                .clear_kv_cache_seq(id, from, to)?,
        };
        Ok(target && draft)
    }
}

struct Sequence {
    id: i32,
    frames: UnboundedSender<Result<Step, ProviderError>>,
    picker: Picker,
    /// The token sampled last, decoded at `position` in the next step.
    next: LlamaToken,
    position: i32,
    max_tokens: Option<u64>,
    prompt_tokens: u64,
    /// The tokens sampled so far.
    reply: Vec<LlamaToken>,
    /// The bytes of a character whose last token hasn't come yet.
    pending: Vec<u8>,
    /// Whether `held` records this sequence's tokens: not past an image.
    tracked: bool,
}

impl Sequence {
    /// Whether the reply is cut off here: at its token limit, once its
    /// tokens no longer fit its `context`, or repeating itself.
    fn cut_off(&self, context: u32) -> bool {
        let limit = self
            .max_tokens
            .is_some_and(|max| self.reply.len() as u64 >= max);
        let tokens = self.prompt_tokens + self.reply.len() as u64;
        limit || tokens > u64::from(context) || repeats(&self.reply)
    }

    fn end(&self, length: bool) -> Step {
        Step::End {
            length,
            prompt_tokens: self.prompt_tokens,
            output_tokens: self.reply.len() as u64,
        }
    }
}

impl<'m> Engine<'m> {
    fn new(model: &'m LlamaModel, files: &Files, size: Size) -> Result<Self> {
        let mtmd = files
            .projector
            .as_deref()
            .map(|projector| load::projector(model, projector))
            .transpose()?;
        let (context, size) = load::context(model, files, size, mtmd.as_ref())?;
        let n_batch = load::batch_size(size);
        Ok(Self {
            model,
            context,
            mtmd,
            size,
            batch: LlamaBatch::new(n_batch, 1),
            n_batch,
            grammars: None,
            held: vec![Vec::new(); size.sequences as usize],
            recurrent: model.is_recurrent() || model.is_hybrid(),
            window: model.n_swa(),
            checkpoints: (0..size.sequences).map(|_| None).collect(),
        })
    }

    fn run(mut self, queue: &Receiver<Job>) {
        let mut waiting = VecDeque::new();
        let mut running: Vec<Sequence> = Vec::new();
        let mut free: Vec<i32> = (0..self.size.sequences as i32).rev().collect();
        let mut turn = None;
        loop {
            if running.is_empty() && waiting.is_empty() {
                turn = None;
                match queue.recv() {
                    Ok(job) => waiting.push_back(job),
                    Err(_) => return,
                }
            }
            turn.get_or_insert_with(|| Turn::take(Library::Ggml)).pass();
            waiting.extend(queue.try_iter());
            while !free.is_empty()
                && let Some(job) = waiting.pop_front()
            {
                if job.frames.is_closed() {
                    continue;
                }
                match self.admit(&job, &mut free) {
                    Ok(Some(sequence)) => running.push(sequence),
                    Ok(None) => {}
                    Err(error) => {
                        let _ = job.frames.send(Err(failure(&error)));
                    }
                }
            }
            if !running.is_empty() {
                self.step(&mut running, &mut free);
            }
        }
    }

    /// Decodes `job`'s prompt in a free sequence and samples its first token,
    /// or answers `None` when the request ended before it did.
    fn admit(&mut self, job: &Job, free: &mut Vec<i32>) -> Result<Option<Sequence>> {
        let marker = mtmd_default_marker();
        let (head, tail) = job
            .prompt
            .find(marker)
            .map_or((job.prompt.as_str(), ""), |at| job.prompt.split_at(at));
        let head = self.model.vocab().tokenize(head.as_bytes(), true, true);
        let (chunks, _bitmaps) = if tail.is_empty() {
            ensure!(
                job.images.is_empty(),
                "the model's chat template left out the request's image"
            );
            (None, Vec::new())
        } else {
            let mtmd = self.mtmd.as_ref().context("this model reads no images")?;
            let bitmaps = job
                .images
                .iter()
                .map(|image| MtmdBitmap::from_buffer(mtmd, image, false))
                .collect::<Result<Vec<_>, _>>()
                .context("couldn't read an image")?;
            let chunks = mtmd.tokenize(
                MtmdInputText {
                    text: tail.to_owned(),
                    add_special: false,
                    parse_special: true,
                },
                &bitmaps.iter().collect::<Vec<_>>(),
            )?;
            (Some(chunks), bitmaps)
        };
        // Each token takes a cell of the sequence's cache, and an image's
        // tokens outnumber the positions M-RoPE gives it, so a prompt is held
        // to its tokens, as llama-server holds it (`task->n_tokens() >=
        // slot.n_ctx`, tools/server/server-context.cpp at b12973).
        let prompt_tokens = head.len() + chunks.as_ref().map_or(0, MtmdInputChunks::total_tokens);
        ensure!(prompt_tokens > 0, "the prompt is empty");
        if prompt_tokens >= self.size.context as usize {
            bail!(TooLong(format!(
                "the prompt is too long: it takes {prompt_tokens} tokens, and the model has {} for each request",
                self.size.context
            )));
        }

        let (id, start) = self.place(&head, chunks.is_none(), free)?;
        match self.decode(job, id, &head, chunks.as_ref(), start, prompt_tokens) {
            Ok(Some(sequence)) => Ok(Some(sequence)),
            Ok(None) => {
                free.push(id);
                Ok(None)
            }
            Err(error) => {
                self.forget(id);
                free.push(id);
                Err(error)
            }
        }
    }

    /// Decodes a prompt in sequence `id`, past the `start` tokens it holds.
    fn decode(
        &mut self,
        job: &Job,
        id: i32,
        head: &[LlamaToken],
        chunks: Option<&MtmdInputChunks>,
        start: usize,
        prompt_tokens: usize,
    ) -> Result<Option<Sequence>> {
        let Some(from) = self.checkpoint(job, id, head, start)? else {
            return Ok(None);
        };
        if !self.feed(job, id, head, from..head.len(), chunks.is_none())? {
            return Ok(None);
        }
        let mut position = head.len() as i32;
        if let Some(chunks) = chunks {
            if job.frames.is_closed() {
                return Ok(None);
            }
            let mtmd = self.mtmd.as_mut().context("this model reads no images")?;
            position = chunks.eval_chunks(
                mtmd,
                &mut self.context,
                position,
                id,
                self.n_batch as i32,
                true,
            )?;
        }

        let history: Vec<LlamaToken> = head
            .iter()
            .copied()
            .chain(chunks.map(text_tokens).unwrap_or_default())
            .collect();
        // Drafting starts once the prompt is in, as llama-server's does; a
        // prompt with images, decoded as embeddings the drafter doesn't take,
        // isn't drafted for.
        if let Decoder::Drafted(drafter) = &mut self.context
            && chunks.is_none()
        {
            drafter.begin(&history)?;
        }
        let mut sequence = Sequence {
            id,
            frames: job.frames.clone(),
            picker: self.picker(job, &history)?,
            next: LlamaToken(0),
            position,
            max_tokens: job.sampling.max_tokens,
            prompt_tokens: prompt_tokens as u64,
            reply: Vec::new(),
            pending: Vec::new(),
            tracked: chunks.is_none(),
        };
        let token = sequence.picker.pick(self.model, &self.context, -1);
        Ok(self.take(&mut sequence, token)?.then_some(sequence))
    }

    fn step(&mut self, running: &mut Vec<Sequence>, free: &mut Vec<i32>) {
        running.retain(|sequence| {
            let open = !sequence.frames.is_closed();
            if !open {
                free.push(sequence.id);
            }
            open
        });
        if running.is_empty() {
            return;
        }
        if matches!(self.context, Decoder::Drafted(_))
            && let [sequence] = running.as_mut_slice()
            && sequence.tracked
        {
            let going = self.step_drafted(sequence).unwrap_or_else(|error| {
                let _ = sequence.frames.send(Err(failure(&error)));
                self.forget(sequence.id);
                false
            });
            if !going {
                free.push(sequence.id);
                running.clear();
            }
            return;
        }
        let decoded = (|| -> Result<()> {
            self.batch.clear();
            for sequence in running.iter() {
                self.batch
                    .add(sequence.next, sequence.position, &[sequence.id], true)?;
            }
            // Past an image, which the drafter didn't take, a sequence isn't
            // drafted for, so the drafter skips its steps.
            Ok(self.context.deref_mut().decode(&mut self.batch)?)
        })();
        if let Err(error) = decoded {
            for sequence in running.drain(..) {
                let _ = sequence.frames.send(Err(failure(&error)));
                self.forget(sequence.id);
                free.push(sequence.id);
            }
            return;
        }
        let mut index = 0;
        running.retain_mut(|sequence| {
            if sequence.tracked {
                self.held[sequence.id as usize].push(sequence.next);
            }
            sequence.position += 1;
            let token = sequence.picker.pick(self.model, &self.context, index);
            index += 1;
            let going = match self.take(sequence, token) {
                Ok(going) => going,
                Err(error) => {
                    let _ = sequence.frames.send(Err(failure(&error)));
                    false
                }
            };
            if !going {
                free.push(sequence.id);
            }
            going
        });
    }

    /// Sends what `token` adds to the reply, or its end; answers whether the
    /// sequence goes on.
    fn take(&self, sequence: &mut Sequence, token: LlamaToken) -> Result<bool> {
        let vocab = self.model.vocab();
        if vocab.is_eog(token) {
            if !sequence.pending.is_empty() {
                let text = String::from_utf8_lossy(&sequence.pending).into_owned();
                let _ = sequence.frames.send(Ok(Step::Text(text)));
            }
            let _ = sequence.frames.send(Ok(sequence.end(false)));
            return Ok(false);
        }
        sequence.reply.push(token);
        sequence
            .pending
            .extend(vocab.token_to_piece(token, true, None));
        let text = written(&mut sequence.pending);
        if !text.is_empty() && sequence.frames.send(Ok(Step::Text(text))).is_err() {
            return Ok(false);
        }
        if sequence.cut_off(self.size.context) {
            let _ = sequence.frames.send(Ok(sequence.end(true)));
            return Ok(false);
        }
        sequence.next = token;
        Ok(true)
    }

    /// Decodes the sequence's next token with what the drafter guesses follows
    /// it, and keeps the guesses its own picks agree with, then its pick after
    /// them: llama-server's speculative step, which verifies a draft by
    /// sampling each position in turn as long as it gives the drafted token
    /// (`common_sampler_sample_and_accept_n`, common/sampling.cpp at b12914),
    /// so the reply is the one decoding a token at a time picks. Answers
    /// whether the sequence goes on.
    fn step_drafted(&mut self, sequence: &mut Sequence) -> Result<bool> {
        let Decoder::Drafted(drafter) = &mut self.context else {
            bail!("the model has no drafter");
        };
        let held = &mut self.held[sequence.id as usize];
        let mut draft = drafter.draft(sequence.position, sequence.next, held)?;
        // The drafter takes the verdict on any draft it made, kept or not.
        let drafted = !draft.is_empty();
        // The guesses leave its cache, where drafting decoded them, before the
        // target's batch comes in at their positions, as llama-server cuts it
        // after drafting.
        let id = Some(sequence.id as u32);
        let cut = drafter.draft_context_mut().clear_kv_cache_seq(
            id,
            Some(sequence.position as u32),
            None,
        )?;
        ensure!(cut, "couldn't take the draft out of the drafter's cache");
        // Only as far as the sequence's context goes.
        let room = self.size.context as i32 - sequence.position - 1;
        draft.truncate(room.max(0) as usize);
        self.batch.clear();
        for (offset, &token) in std::iter::once(&sequence.next).chain(&draft).enumerate() {
            let position = sequence.position + offset as i32;
            self.batch.add(token, position, &[sequence.id], true)?;
        }
        drafter.target_context_mut().decode(&mut self.batch)?;
        drafter.process(&self.batch)?;
        let mut picked = Vec::with_capacity(draft.len() + 1);
        for index in 0..=draft.len() {
            let token = sequence
                .picker
                .pick(self.model, drafter.target_context(), index as i32);
            picked.push(token);
            if draft.get(index) != Some(&token) {
                break;
            }
        }
        let accepted = picked.len() - 1;
        if drafted {
            drafter.accept(accepted as u16)?;
        }
        // The decoded guesses past the last kept one leave both caches, as
        // llama-server's slot memory cuts both contexts (`common_memory`,
        // common/common.cpp at b12914).
        let kept = sequence.position + 1 + accepted as i32;
        if accepted < draft.len() {
            let cut = self
                .context
                .clear_kv_cache_seq(id, Some(kept as u32), None)?;
            ensure!(cut, "couldn't take back the rejected draft tokens");
        }
        held.push(sequence.next);
        held.extend_from_slice(&draft[..accepted]);
        let start = sequence.position;
        for (offset, token) in picked.into_iter().enumerate() {
            sequence.position = start + 1 + offset as i32;
            if !self.take(sequence, token)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Decodes `range` of `head` in sequence `id`, in batches, with logits
    /// for the head's last token when `logits` is set. Answers whether the
    /// request is still open.
    fn feed(
        &mut self,
        job: &Job,
        id: i32,
        head: &[LlamaToken],
        range: std::ops::Range<usize>,
        logits: bool,
    ) -> Result<bool> {
        let start = range.start;
        for (at, chunk) in head[range].chunks(self.n_batch).enumerate() {
            if job.frames.is_closed() {
                return Ok(false);
            }
            let first = start + at * self.n_batch;
            self.batch.clear();
            for (offset, &token) in chunk.iter().enumerate() {
                let position = first + offset;
                let last = logits && position + 1 == head.len();
                self.batch.add(token, position as i32, &[id], last)?;
            }
            self.context.decode(&mut self.batch)?;
            self.held[id as usize].extend_from_slice(chunk);
        }
        Ok(true)
    }
}

/// Whether `reply` ends in one pattern over and over, as vLLM finds one
/// (`check_sequence_repetition`, vllm/v1/core/sched/utils.py at 85a084c),
/// which leaves the sizes to its caller. A scream or a row of dots repeats
/// too, but not for 128 tokens.
fn repeats(reply: &[LlamaToken]) -> bool {
    (1..=128).any(|pattern| {
        let length = 128.max(4 * pattern);
        reply
            .len()
            .checked_sub(length)
            .is_some_and(|start| reply[start + pattern..] == reply[start..reply.len() - pattern])
    })
}

/// Takes the text off `pending`, up to a character still missing bytes. Bytes
/// no character has read as U+FFFD: a model that writes characters a byte at a
/// time, as PaddleOCR-VL does phonetic ones, can get one wrong, which would
/// otherwise lose the whole answer.
fn written(pending: &mut Vec<u8>) -> String {
    let unfinished =
        pending
            .utf8_chunks()
            .last()
            .map_or(0, |last| match std::str::from_utf8(last.invalid()) {
                Err(error) if error.error_len().is_none() => last.invalid().len(),
                _ => 0,
            });
    let rest = pending.split_off(pending.len() - unfinished);
    String::from_utf8_lossy(&std::mem::replace(pending, rest)).into_owned()
}

fn text_tokens(chunks: &MtmdInputChunks) -> Vec<LlamaToken> {
    (0..chunks.len())
        .filter_map(|index| chunks.get(index))
        .filter_map(|chunk| chunk.text_tokens().map(<[LlamaToken]>::to_vec))
        .flatten()
        .collect()
}

fn failure(error: &anyhow::Error) -> ProviderError {
    let message = format!("{error:#}");
    if error.is::<TooLong>() {
        // The code `ErrorReport::is_context_overflow` reads.
        let report =
            ErrorReport::new(ErrorKind::Request, message).with_code("context_length_exceeded");
        return ProviderError::Relayed(Box::new(report));
    }
    ProviderError::Provider(message)
}

#[cfg(test)]
mod tests {
    use super::written;

    #[test]
    fn a_broken_character_is_replaced_and_an_unfinished_one_waits() {
        let mut pending = b"a\xc3".to_vec();
        assert_eq!(written(&mut pending), "a");
        pending.push(0xa9);
        assert_eq!(written(&mut pending), "é");
        pending.extend(b"\xc3b\xffc\xe3\x81");
        assert_eq!(written(&mut pending), "\u{fffd}b\u{fffd}c");
        assert_eq!(pending, b"\xe3\x81");
    }
}
