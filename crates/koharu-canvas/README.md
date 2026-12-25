# koharu-canvas

Koharu's page viewport.

It draws a page with the renderer at display rate and turns the pointer into
edits. It owns the camera, hit-testing, the selection and its handles, the
brush cursor, what a gesture previews, and the gestures themselves, since
they need the page's geometry on every move, so the web interface only picks
tools and shows panels. Where it follows an established product, it cites it;
the links are under [Sources](#sources).

## Goal

Every edit a tool makes goes through the same door as every other writer's. The
canvas reads the project and never writes it: it answers edits, and its host
applies them, so a stroke, a drag, and a model's run land in the project the
same way and undo the same way.

## 1. What it owns

| Part | Model | Cite |
|---|---|---|
| input | W3C pointer events: one stream for mouse, pen, and touch, each with its position, buttons, and pressure; and W3C keyboard events while the host gives the canvas the keys. A key it doesn't take goes back to the host, and a key whose press it took stays its own until released, so holding it never reaches the host halfway. While typing, the text takes its keys, repeats included, a shortcut's letter as the layout types it or, on a layout without Latin letters such as Russian, as its key types on a US layout, and the input method's composition | Pointer Events [Pointer Events]; UI Events [UI Events key] |
| typing | the text typed into: its rich text as typed, its caret and selection, the style held at the caret for the next characters, and the input method's composition, laid out on every change and drawn in its layer's place. Two clicks on it select a word, three its line, and four its paragraph. Undo and Redo take what's typed back and on, a run of typing or of deleting at once, and leave the project's history alone, which would change the text under it. A value the type bar is still choosing, such as a dragged size, shows on its selected characters without changing what's typed, so dropping it leaves nothing to undo. The type bar styles its selected characters and sets ruby over them, or changes the ruby of the base the caret is in, the text as it was kept until the field closes, so cancelling puts it back; moving the caret or changing the text closes it. Leaving it commits one step, none when nothing changed, and a new text is added only with characters in it; a press away from it only commits it, whatever the tool. A box shows its frame's handles, and a drag on one resizes the box, as its own step for a layer, typing going on. A press just outside it, or one with Ctrl or Command, moves it as its own step and typing goes on; Escape drops what was typed | Photoshop edits a type layer in place on its canvas, its input method composing inline [Photoshop inline input], and styles selected characters from its Character panel [Photoshop type]; it keeps an edit when focus moves on [Photoshop edit type], commits type at a click away [Photoshop CC 2019 type], and moves it from just outside it or with Ctrl held [Photoshop type move]; Photoshop Elements selects a word, a line, and a paragraph at two, three, and four clicks, and resizes a type's bounding box by its handles [Elements type keys]; Clip Studio Paint sets a reading over the selected text [CSP readings] |
| cursor | CSS cursors, which the host shows | the CSS `cursor` property [CSS UI] |
| view | where the page shows: the canvas's place in the window, its scale factor, and the camera from page points to the screen's pixels, with pan and zoom, and the view's turn about the middle of what shows the page, which turns the canvas and not the page. Asked to reveal a layer, as Find does with the text it finds, it moves the camera only when some of the layer is out of view, to its middle, and keeps the zoom. Pointer events become page points here and nowhere else; a pan and a zoom work before the turn, so they follow the pointer, and the rulers keep the page's own axes | Photoshop's Rotate View turns the canvas, not the image [Photoshop rotate view] |
| rulers | while the host shows them, along the viewport's top and left, in page pixels from the page's top left: a number at the least step of 1, 2, or 5 × 10ⁿ pixels that keeps the numbers 50 pixels apart on screen, ten ticks to a step, and on each a marker at the pointer. They draw over everything, the page fits in what they leave, and a press on them does nothing | Photoshop's rulers run along the window's top and left, and their markers show the pointer's position [Photoshop rulers]; Clip Studio Paint's ruler bar [CSP grid] |
| grid | while the host shows it, a line every set number of page pixels from the page's top left, each span cut into subdivisions that draw fainter; a level whose lines would fall under 8 pixels apart on screen isn't drawn. While it also snaps, a moved layer's sides or middle, a resized side of a layer not turned, and a drafted text box's or block's corners go to the nearest line within 8 pixels on screen, and Ctrl or Command held lets go. The middle is there so a text centres | Photoshop sets a gridline's spacing and its subdivisions [Photoshop grid], snaps to the grid only while it shows, within about 8 pixels, and lets go while Ctrl is held with the Move tool [Photoshop snapping]; Clip Studio Paint cuts its grid into 4 divisions by default and snaps to it from the View menu [CSP grid] |
| what's shown | the frame the renderer last drew, the page and project it drew, and what each shown layer offers: its frame, its handles, and how it resizes and turns | |
| selection | the selected layers, in the order they were picked, the one the select tool would pick under the pointer, the anchors the direct selection tool picked on the selected text's frame, and where the selected layers lie on the page as they're laid out, a point text's lines included, for the host to place its own controls beside, as Photoshop's Contextual Task Bar sits below a selection. A block's clean-up is picked only from the host's Layers, never by a click or a marquee, and a click picks a raster only where it has a pixel, so the repairs spread over a page's bottom raster don't take a click on the art between them | a layer mask is targeted by its thumbnail in the Layers panel, not on the canvas [Photoshop layer masks] |
| area | what the marquee and the lasso marked of the page's pixels, a byte a pixel: a new shape replaces it, adds to it with Shift held at its press, or takes from it with Alt; a click without a drag, Deselect, or another page drops it. Its edge draws as marching ants, black dashes over white, held still rather than moving, and where it lies on the page goes to the host, which places Generative Fill below it. The host reads it for a fill, which runs as the pipeline's area run, and the area stays to fill again | Photoshop's selection tools make a new selection, add to it, or subtract from it [Photoshop marquee] [Photoshop lasso]; a dashed border shows a selection, which Deselect, Ctrl+D, drops [Photoshop selections]; Generative Fill in the Contextual Task Bar fills a selection after a prompt, or from what surrounds it with none [Photoshop Generative Fill] |
| original | while the host asks for it, the page's scan alone, without its layers; the overlay stays | |
| story | while the host shows the Story panel, each text's frame outlined faintly, and its number in the scene's reading order in a pill centred on the frame's top-left corner, filled for dialogue and outlined for a sound effect; the frame of the text whose entry the pointer is on drawn stronger. The frames draw under the selection's outlines and handles, and the numbers over them, so none hides behind a handle; the handles keep their place and their reach | |
| overlay | outlines, handles, a frame's anchors, the marquee, and each gesture's preview, drawn over the page in screen pixels, so lines and handles keep their size at any zoom. A selected block's mask shows in place of its bounds as a half-red overlay over what it hides, and a selected clean-up with the rest of the page greyed out. A text that runs past its frame has a plus in a hollow square on the frame's top-left corner where the frame is outlined, or beside its Story number, which takes that corner, while Story shows; the text past it still draws, so no line goes missing from an export | selected anchors are filled squares and the rest hollow [Photoshop path selection]; a mask shows as a rubylith, a 50% red overlay [Photoshop layer masks]; "the overflow icon appears on the bounding box" when type doesn't fit it [Photoshop create type], on its lower-right corner, and hides the type past it |
| settings | the tool, the brush, the rulers, the grid, and the theme's colours, which the host owns and the canvas only reads, so the panels and the canvas show one value | |

Tools read the frame that was drawn, never a newer project, so what the
pointer hits is what the user sees.

## 2. Tools

| Tool | Does | Cite |
|---|---|---|
| select | picks a layer with a click, moves the selection with a drag, or copies it with Alt held, the copies selected, picks several with a marquee, and shows what the pointer is over | Photoshop Elements' Move tool copies the selection with Alt held [Elements move keys] |
| transform | moves, resizes, turns, skews, and distorts the selected layers by their handles; Ctrl or Command on a side of a layer that turns, caught anywhere along it, skews the layer along that side, the opposite side staying. On a text's corner, Ctrl distorts it, the corner going where it's dragged alone, and Ctrl+Alt+Shift puts it in perspective, dragging the corner along the side it's dragged more along and the corner across that side the mirror way; that side holds once the drag passes a handle's reach, so the shape doesn't jump to the other side's. A drag that would turn the frame inside out, or bring a corner within a handle's reach of the line between its neighbours, keeps the last shape that didn't, so no side collapses into a point and crushes the text. The text stays editable in perspective, its caret, selection, and frame mapped with it, which Photoshop and Clip Studio Paint leave to a rasterized copy. Shift on a turn holds the layer's top side to 15° steps on the page, so a text set at a slant turns back level. Shift on a move keeps it along an axis or a diagonal, letting go of the grid. Each kind moves by its own values, and a text's frame resizes as the scene's frame does | the scene's per-kind transform follows Photoshop's Free Transform, where Ctrl on a side handle skews, Ctrl on a corner distorts, Ctrl+Alt+Shift on a corner applies perspective, none but skew on type, and Shift holds a turn to 15° steps [Photoshop transform]; Clip Studio Paint transforms a text layer by perspective only once it's rasterized [CSP text editing] |
| direct selection | reshapes the selected text's frame by its anchors: a press on an anchor or a segment drags what it picks, Shift adds to the picked anchors, and a marquee picks those it encloses; the text fits the new shape when the drag ends. A box becomes a path through its corners at its first edit. Delete removes the picked anchors and joins their neighbours, never leaving a ring fewer than three, so a frame stays closed | the Direct Selection tool reshapes a text's path by dragging its anchors [Photoshop text paths], picks segments and anchors by click or marquee, Shift adding [Photoshop path selection], and drags a segment [InDesign paths]; its Delete key would cut the segments at a point, where the Delete Anchor Point tool joins them [Photoshop anchor points] |
| marquee, lasso | mark a rectangle, or a freehand shape closed as the pointer lifts, of the page's pixels as the area | the Rectangular Marquee [Photoshop marquee] and the Lasso, which closes its border on release [Photoshop lasso] |
| text | types point text from a click and a text box over a drag, added when typing commits; a click on a text types into it at the click, as a double click with the select tool does, which picks this tool until that typing ends; with Shift, a click on a text starts a new text over it | Photoshop's point type starts at the point you select on the canvas, and its paragraph type sits inside a bounding box [Photoshop type]; a double click with its Move tool picks the Type tool [Photoshop CC 2019 type] and keeps it after, where Esc leaves an InDesign text frame with the Selection tool [InDesign Esc]; Shift held starts a new type layer at a click on one [Photoshop new type over type] |
| text block | adds a block over the box a drag draws, in the balloon under the box's middle, else the panel, else the page; its source's frame and its mask are the box | a FineReader text area is drawn by dragging over the image [FineReader areas], and Clip Studio Paint's Rectangle frame adds a frame border folder where it's dragged [CSP frames] |
| draw, eraser | paint and erase a raster's or a block's clean-up's pixels along a stroke; on a block's mask, the draw tool uncovers the clean-up whatever its colour, and the eraser hides it. With none of them selected, the draw tool adds a raster on top of the page, over the texts, and the eraser brings the scan back: it takes its stroke out of the masks of the clean-ups that show, which a rerun of inpainting then leaves so, and out of the page's bottom raster. A pen's stroke, the remove tool's too, takes as much of the brush's size at each point as the pen presses there, and a pen's eraser end erases whatever the tool, as the middle button pans | a layer mask is drawn on an alpha scale: the eraser masks more, and any colour uncovers more [CSP layer masks]; a brush's size follows pen pressure [CSP brush dynamics]; the eraser is a pen's button of its own [Pointer Events] |
| remove, clone stamp | paint the area for the inpainting model to redraw, as the pipeline's area run takes it, or copy the page without its lettering from a point set with Alt held, onto the selected raster or clean-up. With none selected, each part of the stroke goes onto the topmost raster or clean-up that shows there, and where only the scan does, onto the page's bottom raster, so the result shows everywhere and covers no lettering, and the user needn't know which layer made a spot to repair it | |
| colour picker | the page's own pixel under the pointer, not the screen's | |
| pan | drags the view; the wheel and a pinch move and zoom it | |
| rotate view | turns the view as the pointer goes round its middle, Shift holding it to 15° steps; Escape, or a double click on its button, puts it upright | Photoshop's Rotate View tool, R, resets by Reset View or a double click on it [Photoshop rotate view], and keeps to 15° steps with Shift and resets with Escape [Photoshop Essentials rotate view] |

## 3. Gestures

A press starts a gesture of its tool, and the gesture takes the moves and the
release that follow.

- **One type per gesture.** Every kind of gesture has its own type in its tool,
  so each step of each gesture is handled, or the build fails.
- **A gesture changes nothing.** It reads the canvas and answers effects: an
  edit, a new selection, a camera, a cursor, or a request to the host. The
  canvas applies those on its own state and passes the rest on.
- **A new layer arrives selected**, in the same answer as the edit that makes
  it, so a text typed with the text tool is selected the moment it's added.
- **A gesture is its button's.** Another button pressed or let go during it
  changes nothing, and it ends when its own button is let go, as W3C Pointer
  Events chords buttons [Pointer Events]. A user on CELSYS's request board
  found Photoshop drawing on through a pen's side button pressed mid-stroke,
  where Clip Studio Paint ends the stroke [CSP side button thread].
- **The brush stays the host's.** A request such as Alt and the wheel asks the
  host to change the brush, and the host decides.

## Sources

Read in November and December 2026.

- W3C: [Pointer Events], [UI Events key], [CSS UI]
- Adobe: [Photoshop type], [Photoshop create type], [Photoshop transform], [Photoshop text
  paths], [Photoshop path selection], [Photoshop anchor points], [InDesign paths], [Photoshop
  inline input], [Photoshop marquee], [Photoshop lasso], [Photoshop selections], [Photoshop
  Generative Fill], [Photoshop rulers], [Photoshop grid], [Photoshop snapping], [Photoshop edit
  type], [Photoshop type move], [Photoshop new type over type], [Elements type keys], [Elements move keys],
  [Photoshop rotate view]
- Photoshop Essentials: [Photoshop CC 2019 type], [Photoshop Essentials rotate view]
- Clip Studio Paint: [CSP layer masks], [CSP brush dynamics], [CSP frames], [CSP readings], [CSP
  text editing], [CSP grid]
- CELSYS's request board: [CSP side button thread]
- ABBYY: [FineReader areas]

[Pointer Events]: https://www.w3.org/TR/pointerevents3/
[UI Events key]: https://www.w3.org/TR/uievents-key/
[CSS UI]: https://www.w3.org/TR/css-ui-4/#cursor
[Photoshop type]: https://helpx.adobe.com/photoshop/desktop/text-typography/type-layers-creation/type-layers-in-photoshop.html
[Photoshop create type]: https://helpx.adobe.com/photoshop/using/creating-type.html
[Photoshop transform]: https://helpx.adobe.com/photoshop/using/free-transformations-images-shapes-paths.html
[Photoshop text paths]: https://helpx.adobe.com/photoshop/desktop/text-typography/text-on-paths-shapes/modify-text-paths.html
[Photoshop path selection]: https://helpx.adobe.com/photoshop/desktop/draw-shapes-paths/create-shapes/select-paths-and-path-segments.html
[Photoshop anchor points]: https://helpx.adobe.com/photoshop/desktop/draw-shapes-paths/create-shapes/add-delete-and-convert-anchor-points.html
[InDesign paths]: https://helpx.adobe.com/indesign/desktop/create-lines-and-shapes/edit-and-style-paths/edit-and-reshape-paths.html
[Photoshop inline input]: https://community.adobe.com/bug-reports-711/p-characters-are-not-displayed-when-typing-japanese-in-photoshop-23-0-and-22-5-2-for-windows-658744
[Photoshop edit type]: https://helpx.adobe.com/photoshop/desktop/text-typography/get-started-with-text/edit-text-on-a-type-layer.html
[Photoshop type move]: https://community.adobe.com/questions-712/area-around-active-text-for-repositioning-has-narrowed-and-clicking-outside-it-commits-the-text-1155357
[Photoshop CC 2019 type]: https://www.photoshopessentials.com/basics/type-changes-photoshop-cc-2019/
[Photoshop Essentials rotate view]: https://www.photoshopessentials.com/basics/photoshop-rotate-view-tool/
[Photoshop rotate view]: https://helpx.adobe.com/photoshop/using/tool-techniques/rotate-view-tool.html
[Photoshop new type over type]: https://community.adobe.com/questions-712/type-tool-edits-existing-text-instead-of-creating-a-new-layer-photoshop-20-0-5-1079860
[InDesign Esc]: https://www.creativetechs.com/2008/01/06/hit-esc-to-exit-a-text-frame-in-indesign-cs3/
[Elements type keys]: https://helpx.adobe.com/photoshop-elements/desktop/keyboard-shortcuts/keys-using-text.html
[Elements move keys]: https://helpx.adobe.com/photoshop-elements/desktop/keyboard-shortcuts/keys-selecting-moving-objects.html
[CSP layer masks]: https://help.clip-studio.com/en-us/manual_en/180_layers/Layer_masks.htm
[CSP brush dynamics]: https://help.clip-studio.com/en-us/manual_en/240_brushes/Customizing_brush_tools.htm
[CSP frames]: https://help.clip-studio.com/en-us/manual_en/540_comic/Frames_and_Panels.htm
[CSP readings]: https://help.clip-studio.com/en-us/manual_en/480_text/Vertical_text_and_readings.htm
[CSP text editing]: https://help.clip-studio.com/en-us/manual_en/480_text/Editing_text.htm
[FineReader areas]: https://help.abbyy.com/en-us/finereader/16/user_guide/editareas
[Photoshop layer masks]: https://helpx.adobe.com/photoshop/using/masking-layers.html
[Photoshop marquee]: https://helpx.adobe.com/photoshop/desktop/make-selections/get-started-selections/make-selections-with-marquee-tools.html
[Photoshop lasso]: https://helpx.adobe.com/photoshop/desktop/make-selections/get-started-selections/isolate-specific-areas-in-images-with-lasso-tool.html
[Photoshop selections]: https://helpx.adobe.com/photoshop/desktop/make-selections/get-started-selections/selection-tools-overview.html
[Photoshop Generative Fill]: https://helpx.adobe.com/photoshop/desktop/create-open-import-images/create-images/edit-images-with-generative-fill.html
[Photoshop rulers]: https://helpx.adobe.com/photoshop/using/rulers.html
[Photoshop grid]: https://helpx.adobe.com/photoshop/desktop/use-grids-measurement-guides/alignment-grids-guides/set-guide-and-grid-preferences.html
[Photoshop snapping]: https://helpx.adobe.com/photoshop/desktop/create-masks/layer-masks/position-elements-with-snapping.html
[CSP side button thread]: https://www.clip-studio.com/clip_site/support/request/detail/svc/54/tid/81141
[CSP grid]: https://help.clip-studio.com/en-us/manual_en/270_canvas/Using_the_ruler_bar_and_grid.htm
