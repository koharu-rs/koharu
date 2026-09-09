use anyhow::Result;
use async_trait::async_trait;
use koharu_scene::{AssetRole, Authored, LanguageTag, Origin, PageScene, SourceText};
use koharu_translator::{SceneRequest, Translator};

use crate::TranslationConfig;

use super::{StageInput, StageProcessor, finish, generation};

const PRODUCER: &str = "dev.koharu.pipeline.scene";

pub(super) struct Processor {
    config: TranslationConfig,
    translator: Translator,
}

impl Processor {
    pub(super) fn new(config: TranslationConfig, translator: Translator) -> Self {
        Self { config, translator }
    }
}

#[async_trait]
impl StageProcessor for Processor {
    fn model(&self) -> &'static str {
        Translator::model(&self.config.model)
    }

    fn skip(&self, input: &StageInput) -> Result<bool> {
        if input
            .scene
            .component::<PageScene>(input.page)?
            .is_some_and(|scene| matches!(scene.text.origin, Origin::User))
        {
            return Ok(true);
        }
        Ok(input
            .scene
            .asset(input.page, &AssetRole::new("source")?)?
            .is_none())
    }

    fn unload(&self) -> bool {
        self.translator.unload()
    }

    async fn load(&self) -> Result<()> {
        self.translator.load_model(&self.config.model).await
    }

    async fn process(&self, input: StageInput) -> Result<koharu_scene::Patch> {
        let mut source_texts = Vec::new();
        if let Some(group) = input.scene.page(input.page)?.text_group()? {
            for layer in group.text_layers()? {
                let Some(source) = layer.content()?.source()? else {
                    continue;
                };
                let text = source.text.value.trim();
                if !text.is_empty() {
                    source_texts.push(source.text.value);
                }
            }
        }
        let image = input
            .images
            .get(&input.scene, input.page, "source")
            .await?
            .ok_or_else(|| anyhow::anyhow!("scene description requires a source page image"))?;
        let mut request =
            SceneRequest::new(self.config.target_language, image).with_source_texts(source_texts);
        if let Some(instructions) = self.config.instructions.as_deref() {
            request = request.with_instructions(instructions);
        }
        let (provider, text) = self
            .translator
            .describe(&self.config.model, self.config.generation, request)
            .await?;
        let language = LanguageTag::new(self.config.target_language.tag())?;
        let generated = generation(PRODUCER, provider)?;
        let mut edit = input.scene.edit_as(generated.clone());
        edit.observe::<PageScene>(input.page)?;
        if let Some(group) = input.scene.page(input.page)?.text_group()? {
            for layer in group.text_layers()? {
                edit.observe::<SourceText>(layer.content()?.id())?;
            }
        }
        edit.set(
            input.page,
            &PageScene {
                text: Authored::generated(text, generated),
                language: Some(language),
            },
        )?;
        finish(edit)
    }
}
