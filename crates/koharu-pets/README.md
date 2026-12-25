# koharu-pets

Koharu's desktop pets: what each one does, and the picture of her doing it.

It opens no window and knows no system. The desktop tells a pet where the
screens and the pointer are and what Koharu is doing, moves her on a little at
a time, and shows the pictures. Where it follows an established product, it
cites it; the links are under [Sources](#sources).

## Goal

A pet lives on the desktop beside the user's work, so she must never be in its
way: she costs little, waits for the GPU rather than having a model wait for
her, and takes no click that isn't on her.

## 1. A pet

A release of [koharu-rs/pets] holds each pet as a Spine skeleton, its atlas, and
her part of `pet.json`, which says which clip answers what. Her clips and her
manners are the release's, so a new pet needs no code here beyond her name.

| What happens | What she does |
|---|---|
| nothing | rests, now and then does something of her own, by its weight, and turns her head to the pointer; ten quiet minutes put her to sleep |
| a click | reacts, and loses her temper at one too many |
| a drag | hangs from the pointer, and falls to the floor when it lets go |
| the pointer rubs her head | enjoys it |
| Koharu translates, cleans, or downloads | does so too until it's over |
| a run ends | cheers if it was a long one, and despairs if a page failed |

- **Her floor** is the bottom of a screen's work area, which leaves the taskbar
  or the dock free. When a screen goes away she moves to the nearest one.
- **No jumps.** What Koharu does changes her at the end of the clip she plays;
  only a hand on her does at once.
- **Clips are checked as she loads**, so a release that lacks one fails then and
  not in the middle of a day.

## 2. Her picture

| Part | Model | Cite |
|---|---|---|
| drawing | the process's one GPU, with four samples a pixel, on a texture read back to memory, as each system takes a see-through window's pixels from there | |
| waiting | none: a picture is taken once the GPU has finished it, and only then is the next one started, so a busy GPU gives fewer pictures and not a stuck thread | |
| frame | all that her clips can cover, whichever way she faces. It keeps its size, so a window of it does too | |
| covered part | only what she covers now is read back and shown, usually a third of the frame | |
| atlas | each page halved while it still holds a pixel for each of the screen's, so a small pet takes little memory | |

The skeleton is posed by [spine2d], pinned to one version, as another may read
a rig otherwise and draw her wrong.

## 3. The art

The pets aren't Koharu's to license. DeepSeek is redrawn after 上善无形 and
ZipZipPipe under CC BY-NC-SA 4.0, and Koharu is fan art of *Blue Archive*. Both
are for non-commercial use only. The terms travel with the art, in the
release's `ART-LICENSE.md`, and the docs' settings page credits the artists.

## Sources

Read in December 2026.

- [koharu-rs/pets], [spine2d]

[koharu-rs/pets]: https://github.com/koharu-rs/pets
[spine2d]: https://crates.io/crates/spine2d
