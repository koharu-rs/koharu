# koharu-export

A project's pages as files.

It writes every page of a project, or some of them, as PNG, JPEG, WebP, or PSD
files in a folder, as a CBZ of images, or as a PDF. The renderer draws each
page, so a file shows what the editor shows.

## Goal

An export is the same whoever asks for it: the editor's menu and the agent's
`export` tool write the same files under the same names.

## 1. Files

| Format | Written as |
|---|---|
| PNG | one file a page, without loss, holding only the channels its page needs: gray or RGB when they hold it exactly |
| JPEG | one file a page at a quality from 1 to 100, drawn over white, since JPEG has no transparency |
| WebP | one file a page at a quality from 1 to 100; a page is at most 16,383 pixels a side, which is libwebp's limit |
| PSD | one layered document a page, as `koharu-psd` writes it |
| CBZ | one archive of the pages as PNG, JPEG, or WebP files, stored as they are, since deflate gains nothing on them |
| PDF | one document of lossless images at 300 DPI, which import renders PDFs at, so a page comes back with the same pixels |

- **Names.** A page's file takes its number in the project, in three digits or
  more, whichever pages go with it, so one exported again replaces its own
  file. A CBZ's pages are named the same way.
- **A long strip.** As PNG, JPEG, or WebP files, or in a CBZ, the pages a long
  strip was cut into on import go out as that strip again: one image under its
  first page's number. A JPEG holds one up to 65,535 pixels tall, and a WebP
  up to 16,383; a taller one fails before any page is drawn.
- **Order.** Pages go out in the project's order, whatever order they were
  asked for in.
- **A failure** on one page of a folder of files leaves the files before it,
  and names them.
- **One at a time.** An export asked for while another writes is refused, not
  kept waiting, so two never write the same file.
