# koharu-pipeline

Koharu's models, run over a project's pages.

One click runs every stage on every page, and every stage also runs by hand on
a page, a block, or a painted area. The app's buttons, its canvas, and the
agent all start runs the same way. Where it follows an established product, it
cites it; the links are under [Sources](#sources).

## Goal

A run does what it was asked, on what it was given, and writes the scene's
own fields, so a new model for a stage writes what the old one did. Nothing
reruns because something it read changed, and a run never decides that a page
needs no work.

## 1. Requests

A request is a target, a set of stages, and optionally settings for that run
only.

| Target | Stages | For |
|---|---|---|
| the project, or some pages | any of detect, recognize, inpaint, and translate | one click; detection again with new thresholds |
| some blocks | recognize, inpaint, and translate | reading a block you drew; translating again after fixing a line |
| a painted area | inpaint, with an optional prompt, onto a new raster, a raster or a clean-up it names, or the layers that show there, under the lettering | the remove brush, as Photoshop's Content-Aware Fill [Photoshop Content-Aware Fill] and Generative Fill [Photoshop Generative Fill] fill a selection |

- **A run starts fresh.** It runs every stage it's given on everything it
  names, replacing what's there. To go on with an unfinished chapter, run the
  remaining pages.
- **A stage never runs another.** A stage with nothing to do, such as
  recognition on a page of artwork, does nothing, and that isn't a failure.
- **A model can overwrite anything,** the user's own edits included, and undo
  is the way back. A lock is the exception: no stage writes a block that is
  locked or in a locked layer, and detection leaves a locked layer with the
  panels and balloons holding it, and adds no second block over a block it
  leaves.
- **A request that can't run fails at once**: no stages, detection on blocks, a
  stage other than inpainting on an area, translation of blocks by an image
  model, which draws whole pages, or a page or block the project doesn't hold.
- **What a run told** is kept in order as it's told, the last event saying how
  it ended, so a caller that looks late still sees everything, as ComfyUI keeps
  a prompt's history [ComfyUI routes].
- **Each run is traced**: a span from its queuing to its end, under whatever
  asked for it, and one for each page stage while it runs.

## 2. Stages

Each stage reads a page, runs its model, and writes its results as one undo
step per page, labelled with the stage's name. A stopped run writes nothing
more. Only a stage knows its models.

| Stage | Default model | Reads | Writes |
|---|---|---|---|
| detect | Koharu Layout HighRes, and YuzuMarker.FontDetection with `detector.style` | the scan | panels, balloons with outlines, and blocks in reading order, in place of the ones there and over the page's bottom raster, where repairs to the scan lie; each block's source frame, tilt, direction, and mask, and with `detector.style`, the kind of face its text is lettered in |
| recognize | Manga OCR AR | the scan inside each block's source frame, with other blocks' glyphs blanked | the source's wording and its language |
| inpaint | LaMa | the scan, each block's mask, its balloon, and its panel; for an area, the page as drawn without its lettering | the block's clean-up under its mask; for an area, that part of the raster or the clean-up it names, whose mask opens there, or a new raster limited to it by a layer mask |
| translate | Index-Translate 9B | the page's sources in reading order, and with vision the scan; for an image model, the scan, or each block's mask and what it covers of it | each block's translation: wording, language, and placement; by an image model, a raster on top of the page |

Every stage also records its C2PA action on the layers it wrote, and detection
its scores in its own namespace. Detection records each source's size, line
width, ink as its fill, and outline as its stroke. Lettering over art is
outlined, such as in white around black, and the outline, the tone that lies
all around what it encloses, isn't its ink: on 28 pages of four works, at most
half of plain lettering's ink lies so around its counters.

With `detector.style`, detection also reads each text's and sound effect's
face: how likely each
kernel of CJK font is,
such as antique, gothic, rounded, or mincho, the probabilities of
YuzuMarker.FontDetection's 6,150 fonts summed by the kernel table published
beside its weights, and its glyph stroke over its size, both in its own
namespace. On 318 crops of Manga109 the port's kernels came within 0.001 of
PyTorch's in BF16, median, and the likeliest agreed on 314. It reads each
lettering in five crops, its box with 0, 3, 7, 12, and 20% more on each side,
and keeps their mean: YuzuMarker trains on 7%, and its reading moves with the
margin. On Manga109, moving one crop's 7% to 3% or 12% changed the style
placed for 8% of balloon texts, 17% of free texts, and 18% of sound effects,
and the mean of five for 1%, 4%, and 2%.

There's no typesetting stage. Placement puts a translation in its room in its
balloon, or in its source's frame when it's free or a sound effect, and fits it
`best`, so resizing a balloon reflows the text. A balloon text's room reaches
half the page's size past the lines splitting the balloon among its texts,
which aren't drawn, so within a three-quarter margin its letters keep a quarter
of their size off them: a short text whose share narrowed away from the
balloon's side fitted only at its wide end. It gives the translation its
source's kernel, as Japanese editors letter each kind of line in its own kind
of face [Manga font kinds], whose style Settings or the project sets, and
nothing else of its font:

- A balloon is a box when four-fifths or more of its outline, simplified to
  within a fiftieth of its diagonal, runs within 10° of horizontal or
  vertical. Narration and monologue sit in boxes, one or two run together,
  often in a face of their own, where speech balloons curve and a shout's
  spikes run diagonal. In chapter 119 of Tensei Goblin, 22 of the 28 balloon
  texts read as mincho, its narration, sat in boxes, against 1 of the 36 read
  as antique and none of the 10 gothic shouts.
- A source's reading is first multiplied by the square root of the mean of
  the project's other readings of its kind: texts in speech balloons, texts
  in boxes, texts outside both, or sound effects. A reading the crop swings
  then doesn't stand alone.
- A text or a sound effect takes the likeliest kernel of its likeliest group,
  the scene's, when that group's kernels sum to 0.6 or more, as detection
  splits a face among the kernels of its look; else, or with none read,
  antique.
- A text in a speech balloon that this places as antique or mincho takes the
  project's dialogue face of the two instead, as a book keeps one face from
  balloon to balloon. The font network knows 21 antique fonts against 1,189
  mincho ones and reads antique's kana as mincho, so one book's dialogue would
  otherwise change face from line to line: in Dorohedoro's first volume, 117
  of 150 pages mixed the two in their balloons. The face is mincho when five
  or more of the dialogue's kanji-heavy texts, those whose Han is 40% or more
  of their Han and kana, read as the mincho kernels at 0.7 on average.
  Antique sets its kanji in gothic, so on Manga109 the books in mincho read
  0.92 and 1.00 and those in antique 0.26 at most; otherwise it's antique. A
  text placed in any other face, such as a gothic shout or a rounded thought,
  and a box's or a free text, keeps its own.
- The mincho group takes 0.995: antique kana with gothic kanji, the commonest
  dialogue face, often reads as it past 0.9, as the font network knows few
  antique fonts. On Manga109 that letters 87 of 91 mincho texts as mincho and
  27 of 48 antique ones, where 0.9 lettered all of both. Kana alone can't tell
  mincho, fangsong, kaisho, or textbook from antique, so a source with no Han
  character counts them as antique.
- A source whose stroke is 1.3 times the median of the dialogue's or more is
  set at weight 700, as a shout's heavy face is. The dialogue is the texts in
  speech balloons read as antique or mincho, or every text outside them when
  none is in one:
  the project's, not a page's, as a page of mostly monologue would weigh
  rounded gothic as its dialogue.

- **Size.** A letterer keeps one size for a page's dialogue [Manga balloon
  basics]. A page's is the median of the largest its texts' rooms hold in whole
  words, measured with the renderer, whatever its sources' own: its texts in
  balloons, or every text when none is in one, as a running head's or a title's
  widened frame holds far more than a balloon: two had set a page's one
  balloon text past it at nearly three times its source's size. A text that
  would draw smaller is brought up to it as far as its room allows, and one that
  fits larger stays so: small text can't be read, and a large line in a large
  balloon is a shout. One whose lines would span under half its room across
  them at that size grows toward its source's size, as large as the balloon
  holds up to it within an eighth of an em of its border, and when its lines
  still span under half the balloon, past the border until they span half or
  reach the source's size: a word as wide as a narrow balloon left it mostly
  empty, where the original shouted, and its source's size whole overfilled
  tall balloons whose lines it multiplied. Of a chapter's 92 balloon
  texts, those that looked empty spanned at most 0.38 of their rooms, the rest
  0.59 or more. A run on some blocks measures the page's other translations
  too.
- **Margin.** A balloon's text has a letter's width of air [Comicraft glossary].
  One under the page's size has as much of it as holds that size, down to three
  quarters, and one its balloon holds at only about the page's size narrows it
  the same way until it draws 15% larger: half held text 15 to 17% larger but
  set letters against the border, where a line height of 1 rather than 1.2 gives
  2%.
- **Free text.** A vertical source's column holds a word or two of a horizontal
  translation, so its frame widens until it holds the page's size, or a sound
  effect's its source's when that's smaller: along the lines to two and a half
  times its width but not past its longer side, then across them to three lines,
  in its panel and off the page's other texts and balloons. Without that limit a
  text covered a face beside it. A margin narrows and a frame widens as far as
  they may before a word is hyphenated to reach the size.
- **Overflow.** A balloon's text its room still holds under nine tenths of the
  page's size, as a word wider than a narrow balloon leaves it, keeps the size
  and runs past the balloon, above and below it rather than past its sides,
  centred, hyphenated as far as that keeps it nearer, and outlined as text on
  art is: smaller text stands out among its page's more than text past a
  balloon's edge. It stays on the page and out of other balloons. A free text
  doesn't run past its frame, as one still small in its widest, such as a
  chapter's subtitle under its title, is a smaller text.
- **Clear of each other.** Last, a free text, a sound effect, or a balloon's
  text running past it or lifted to its source's size shrinks as far as keeps
  its lines, grown by an eighth of its size, off the other texts' lines and
  sources, whose clean-up, drawn over an earlier layer, hid an overflowing
  letter. Sound effects move first and then free texts, each the largest
  first, so a balloon's text keeps its size. A free text or sound effect
  shrinks to half at most, as a quarter drew some at 2 to 4 pixels; a sound
  effect no size clears takes the size covering least dialogue; a balloon's
  text shrinks back to what its room holds or the page's size at most. Sound
  effects filling widened frames had covered balloons' texts and each other. A
  remark written across the edge of a balloon holding other texts is a free
  text, as its share of the balloon would be its narrow source box.
- **Lines** are centred, or in Japanese and Chinese started together at the top
  or the left, as JLREQ aligns a line to its head [JLREQ].
- **Fill and stroke** are its source's, the stroke's width in proportion to its
  size, at most an eighth of it, as a sound effect's measured outline scaled to
  a size read small from its source had come to a third. One whose source has no
  outline gets a stroke, black around a light fill and white around any other,
  which keeps it legible on art, tone, or a balloon's border: a sound effect a
  sixteenth of its size, and a text an eighth, in a balloon too, where lifted
  and overflowing texts had lost their letters on tone. On paper of the stroke's
  colour it can't be seen, and looking for low contrast under the text missed
  one over foliage and those crossing a panel's border; placement doesn't read
  the page's pixels.
- **Direction.** It's vertical only when its source is and the target is
  Japanese or Chinese; any other language runs horizontally, turned by its
  source's tilt.

## 3. Inpainting

A block's mask reaches 3 pixels past its glyphs by default, or slivers of letter outlines
stay outside it, but never into another lettering's box, where its clean-up
would cover the neighbour's translation. A glyph two masks take in is the one's
whose box is nearer it, and the smaller box's inside both, or it would be in
neither.

Most lettering sits on plain paper or a gradient, which a fill rebuilds
exactly without a model call, so the model comes last. Each lettering's
surroundings are read on a ring of unmasked pixels just past its mask, inside
its balloon or panel, and the first tier that can rebuild the ring fills the
mask:

| Tier | When | Fill |
|---|---|---|
| one colour | every ring pixel, in its balloon or not, is within 16 levels of their median; or the ring is within 10 levels of its median on average, with no pixel 64 away | the median |
| a smooth background | the same, after a plane fitted to the ring | Telea's fast marching, ported from OpenCV [OpenCV inpaint] |
| the model | anything else: lettering crossing its balloon's outline, a line or art against it, screentone, or a ring too small to read | the inpainting model |

The second is read again around each separate piece of the mask, since
detection can mask a stray piece on other paper or on a balloon's line. What of
a piece is past its balloon's outline, or is a line or art that goes on outside
the mask, is left to the model.

The model redraws in windows at the page's own scale, each lettering with 256
pixels of context around it, merged with the windows it overlaps while the
merge stays within a megapixel. A window never spans two panels. An edit model
draws a window past a megapixel, around one large lettering or area, at a
megapixel, and its redraw is scaled back.

| Inpainter | Redraws | Takes a prompt | Keeps |
|---|---|---|---|
| LaMa | the mask | no | the mask's pixels |
| FLUX.3 Klein, Qwen-Image 2.1 Turbo and Uncensored, Ideogram 4.6 dev | the whole window, edited with the window as its reference, the way the models' makers publish editing, since none ships inpainting [FLUX.3 Klein] [Qwen-Image 2.1] [Ideogram 4.6] | yes: an area's own, or else the settings' | the window, its colours matched to the original's away from the mask: a block the part within 256 pixels of its lettering, an area all of it |

What a model keeps shows through the mask, as Photoshop keeps a Generative
Fill result whole on its layer, under a layer mask the user can paint to show
more of it [Photoshop combine variations].

## 4. Translation

Translation is a turn per page in page order, and translating blocks is a turn
of their page. Each turn goes after a history of the project's earlier pages as
they are now: each page's texts that have a translation into the target, typed
or the model's, and those translations as its answer. A name the user fixes is
what the model reads from the next page on, and reopening the project, or
changing the model or the instructions, loses nothing.

- **A page** is its unlocked texts as a JSON object keyed by reading order, and
  the answer must keep the keys and leave no text blank. One still without such
  an answer after it's asked again fails.
- **A page that got no answer** is asked again by why:

  | Why | Asked again |
  |---|---|
  | its answer is broken or misses a key | once, told what's wrong |
  | its answer copies the page before's for different texts | once, without the history it copied |
  | its provider blocked it, or its answer, for its content | once, without the history, which may be what's blocked |
  | it doesn't fit the model's window, or a model that doesn't say its window cut its answer off | once, with the older half of the history dropped |
  | its answer leaves a text blank, as when a sentence split over balloons ends sooner in the target | once as it was, or a local model as below |
  | a local model's answer was cut off, as one that repeats itself is, or leaves a text blank | twice, at 0.4 and 0.8, as Whisper falls back [Whisper]: greedy, it would come out the same |
- **A text given back unchanged**, such as a copyright line, keeps its own
  lettering: its clean-up is hidden and it gets no translation.
- **Vision** shows the model the scan, 1,280 pixels on its longer side, ahead
  of the texts; a model that reads no images goes without it. **Reasoning** lets
  it think first, and the answer is held to the schema once the thinking ends,
  at the model's own level unless set, or off. On 16 pages with Index-Translate
  9B, neither read better and both cost time, so vision is off and reasoning the
  model's own unless set.
- **The history** holds each page's texts and translations, not its image or
  the model's reasoning, and starts where it started for the page before, so a
  local model reuses what it read.
- **The system prompt** is Index-Translate's structured-data template
  [Index-Translate] in English, fixed, naming the target by its plain English
  name from CLDR [CLDR]. It keeps the JSON the answer is parsed by, which a
  user's edit could otherwise drop. The user's instructions, in any language
  and form, follow it as written.
- **A full history** starts again from as many of the newest pages as a
  compaction keeps, and it does so for the first page translated after the
  project opens. Its tokens are counted by how the provider counted the last
  request against rig's estimate, which undercounts Japanese and Chinese.

An image model draws the translation instead, as `translator.mode` asks. Each
page is drawn by itself, with no history, and needs no recognition:

| Mode | The model gets | Goes on the page |
|---|---|---|
| `page` | the scan | the page as it drew it, art included, which it can change |
| `filtered` | the page's lettering alone, what its blocks' masks cover laid on white, light ink turned dark | the lettering it drew, over the blocks' clean-ups, so detection and inpainting run first as they do for text |

- **The art of a filtered page** never leaves Koharu, but for the few pixels a
  mask reaches past its glyphs. What comes back is read as ink by how dark it is
  and drawn in the ink of the source it's nearest, as a translation runs wider
  than the column it's from.
- **What was drawn before** goes when the page is translated again, by either
  kind of model, unless it's locked. A filtered page's blocks lose the
  translations they had, which would show under the new lettering.
- **The prompt** is Koharu's, naming the target as the system prompt does, with
  the user's instructions after it. On a whole page it translates sound effects
  only with `detector.onomatopoeia`.

## 5. Running

- **Models** load the first time a stage needs one, on the one thread that owns
  them, so each load sees the memory actually free. Nothing is unloaded to make
  room: a model that doesn't fit fails, naming the free memory. A model leaves
  when the settings switch away from it, when asked, or when the pipeline ends.
  One no setting uses, which a run brought as Generative Fill's does, leaves
  five minutes after a run last ended, as Ollama keeps a model five minutes
  after its last request [Ollama keep_alive], so filling again doesn't load it
  again.
- **One call at a time** on that thread, so peak memory is every loaded model
  plus the largest working set, and running out never depends on timing. A
  local language model decodes on its own thread beside it, taking turns on the
  GPU with stable-diffusion.cpp's models on CUDA, and with every model on ROCm.
  So does PaddleOCR-VL, which llama.cpp runs too.
- **Pages in flight.** Up to three: one reading its input, one on the model,
  and one writing its result.
- **Order.** A run is a graph of its pages' stages: detection before a page's
  other stages, recognition before its translation, and each page's translation
  before the next page's. Runs on blocks or an area go first, then runs on
  pages in the order they came, so an interactive run goes ahead at its next
  model call. Recognition takes up to eight pages waiting for the same model at
  once; PaddleOCR-VL, which takes longest, reads them one by one and writes each
  as it's read.
- **Failure.** A page the translation model blocks, can't fit, or answers with
  nothing it can take, fails alone: it's named with the reason, and the run goes
  on. So does any page an image model draws nothing for, as a vendor refuses one
  in more ways than can be told from its other failures. Any other
  failure would come again with the next page, so it ends its run, a panic
  included. What it finished stays. Stopping is the same without the error, for
  every run, and cuts short a diffusion model's redraw under way.

## 6. Settings

The section fails to parse when a threshold isn't between 0 and 1, the dilation
isn't a whole number of pixels up to 255, or the target is a language CLDR
doesn't name in English.

| Key | Default |
|---|---|
| `detector.model` | `koharu-layout-highres` |
| `detector.onomatopoeia` | `false`, which keeps none, as a threshold of 1 does, since the model keeps only scores above it |
| `detector.style` | `false`, which loads no font model and letters every text in antique |
| `detector.dilation` | 3 pixels |
| `detector.thresholds.text`, `onomatopoeia` | the model's own; balloons and panels always take the model's |
| `recognizer.model` | `hayai-ocr`, or `manga-ocr-ar`, `baberu-ocr` or `paddle-ocr-vl` |
| `inpainter.model` | `lama`, or `flux3-klein`, `qwen-image`, `qwen-image-uncensored` or `ideogram-4.6` |
| `inpainter.fill` | `flux3-klein`, or another inpainter, the one Generative Fill's bar picks and keeps, as Photoshop's Generative Fill keeps its own model [Photoshop Generative Fill] |
| `inpainter.prompt` | asks the model to remove all text and keep everything else, for a run that brings none |
| `translator.mode` | `text`, or `page` or `filtered`, which take an image model |
| `translator.model` | `koharu/index-translate-9b` |
| `translator.target` | `en` |
| `translator.instructions` | none |
| `translator.vision` | `false` |
| `translator.reasoning` | the model's own, or `off` or an effort level, one word |

Manga OCR AR is CC BY-NC-SA 4.0, so a user who picks it is held to
non-commercial use. Ideogram 4.6 dev is under Ideogram's Non-Commercial Model
Agreement, which allows commercial use only below 1 million US dollars in
annual revenue. Telea's port keeps OpenCV's BSD-style license, so this
crate's license is `MIT OR Apache-2.0 AND BSD-3-Clause`.

## Sources

Read in November 2026.

- Adobe: [Photoshop Content-Aware Fill], [Photoshop Generative Fill],
  [Photoshop combine variations]
- Editing models: [FLUX.3 Klein], [Qwen-Image 2.1], [Ideogram 4.6]
- [ComfyUI routes], [Ollama keep_alive], [OpenCV inpaint], [CLDR], [Index-Translate], [JLREQ], [Whisper]
- Lettering: [Manga balloon basics], [Comicraft glossary], [Manga font kinds]

[Photoshop Content-Aware Fill]: https://helpx.adobe.com/photoshop/desktop/repair-retouch/remove-objects-fill-space/adjust-content-aware-fill-settings.html
[Photoshop Generative Fill]: https://helpx.adobe.com/photoshop/desktop/create-open-import-images/create-images/edit-images-with-generative-fill.html
[Photoshop combine variations]: https://www.adobe.com/learn/photoshop/web/combine-variations-generative-fill
[FLUX.3 Klein]: https://docs.comfy.org/tutorials/flux/flux-3-klein
[Qwen-Image 2.1]: https://github.com/QwenLM/Qwen-Image-2.1
[Ideogram 4.6]: https://github.com/ideogram-oss/ideogram4.6/tree/8d4685de27e2ba222dee8c757842c923f4cbb67d
[ComfyUI routes]: https://docs.comfy.org/development/comfyui-server/comms_routes
[Ollama keep_alive]: https://docs.ollama.com/faq
[OpenCV inpaint]: https://github.com/opencv/opencv/blob/fe38fc608f6acb8b68953438a62305d8318f4fcd/modules/photo/src/inpaint.cpp
[CLDR]: https://cldr.unicode.org/
[Index-Translate]: https://huggingface.co/IndexTeam/Index-Translate-9B
[Manga balloon basics]: https://www.linkedin.com/pulse/manga-lettering-balloon-basics-phil-christie
[Manga font kinds]: https://manga.jp.net/knowhow/150924font/
[Comicraft glossary]: https://balloontales.com/?p=418
[JLREQ]: https://www.w3.org/TR/jlreq/
[Whisper]: https://github.com/openai/whisper/blob/86098128c0b4f24f0e2aa2994de830614b474227/whisper/transcribe.py#L184-L224
