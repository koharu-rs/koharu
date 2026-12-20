//! Drawing, with a tool the program's agent has and its sessions offer no model
//! for: a program of its own runs an agent with that tool alone, on an image in
//! its folder.

use std::sync::Arc;

use anyhow::{Context as _, Result, ensure};
use indoc::{formatdoc, indoc};

use super::{
    program,
    session::{Process, Session, failed},
};
use crate::reply::Part;

/// The tool, which the agent has in place of every other.
pub(crate) const DRAW: &str = "generate_image";

/// The agent, as a file its folder describes it by.
const AGENT: &str = indoc! {"
    ---
    name: draw
    description: Draws an image again
    tools: [generate_image]
    excludeDefaultComponents: true
    ---
    Call generate_image once on the image you are given. Reply with only the path of the image it made."};

/// The image `png` drawn again as `prompt` asks.
pub(crate) async fn draw(png: &[u8], prompt: &str) -> Result<Vec<u8>> {
    let folder = tempfile::tempdir()?;
    let agents = folder.path().join(".agents").join("agents");
    fs_err::create_dir_all(&agents)?;
    fs_err::write(agents.join("draw.md"), AGENT)?;
    let image = folder.path().join("image.png");
    fs_err::write(&image, png)?;
    // Where the program keeps what its tools make.
    let made = folder.path().join("gemini/antigravity-cli/brain");

    let process = Process::agent(program::get().await?, folder, "draw", DRAW).await?;
    let (mut session, _) = Session::open(Arc::new(process), "").await.map_err(failed)?;
    let prompt = formatdoc! {"
        Call generate_image with {image} as its reference image and everything below as its prompt, word for word.

        {prompt}",
        image = image.display(),
        prompt = prompt,
    };
    session.prompt(vec![prompt.into()])?;
    let mut said = String::new();
    loop {
        match session.next().await? {
            Part::Text(text) => said.push_str(&text),
            Part::End { .. } => break,
            _ => {}
        }
    }
    let path = fs_err::canonicalize(said.trim().trim_matches('`'))
        .with_context(|| format!("Antigravity drew no image: {said}"))?;
    ensure!(
        path.starts_with(fs_err::canonicalize(made)?),
        "Antigravity drew no image of its own: {said}"
    );
    Ok(fs_err::read(path)?)
}
