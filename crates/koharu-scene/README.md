# koharu-scene

Koharu's scene graph.

Every element of this schema copies something an established editor or format
already has, and cites it. Nothing is new. Where sources differ, Photoshop and
Clip Studio Paint win, as for all editor behaviour in Koharu. The links are
listed under [Sources](#sources).

## Goal

A schema that lasts through workflow changes. The workflow (detect, OCR,
translate, inpaint, typeset) will change, and so will the model behind each
step, but a manga page keeps its parts: panels, balloons, and texts, each text
lettered again in translation. So the schema names those parts, never a step:

1. **Layers**: pages, each with its background and a tree of groups, images,
   rasters, shapes, text, and masks, as Photoshop has them, for any editing.
2. **Manga kinds**: panels, balloons, and blocks, as Clip Studio Paint keeps
   frames and balloons beside its ordinary layers. A block is one text of the
   page, with its source, its translation, its mask, and its clean-up, so each
   step writes fields of a block, and a new model writes the same fields.
3. **Attributes**: namespaced data for tools, which the renderer never reads,
   including a C2PA record of what a model did.

The last writer of any value wins, model or user. [Section
4](#4-how-the-translation-workflow-uses-it) shows what each step and each manual
fix writes.

## 1. Layers

### Project and pages

| Element | Model | Cite |
|---|---|---|
| project | ordered pages, imported files, a `version`, and `meta`: what it holds beyond its pages, as one value, so holding more is adding a field to it. Its `styles` are its own face for each kernel in each script, which it starts with from Preferences and keeps | a Clip Studio Paint EX work is one management file over its pages [CSP pages]; a Figma file keeps each image once, fetched by hash with `getImageByHash` [Figma image paint]; an OpenRaster image must carry a `version` [OpenRaster]; an MBTiles file keeps its own facts in its `metadata` table [MBTiles]; an InDesign document holds its own character styles [InDesign character styles], taking the styles made with none open when it's new [InDesign styles], and a Google Docs document keeps its own until Use my default styles [Google Docs styles] |
| page | a stored id, a `size`, a `background`, its layers, and their pixels | each Clip Studio Paint page has its own canvas size [CSP page size]; a PSD document has a width and height [PSD spec]; each Photoshop artboard has its own size [Photoshop artboards]; a Figma page is a node with an `id` [Figma nodes] |
| `background` | none, or an imported file's content hash, `visible`, and the `region` of the file it shows when it shows only part; drawn first, under every layer, at the page's origin. A page made from a file has that file, or a region of it, as its background, at its size, so a long strip cut into pages is kept as one file | Photoshop's Background is the bottom-most layer, an image has only one, and its stacking order, blending mode, and opacity can't change [Photoshop Background]; a IIIF canvas is painted with a region of an image, selected by `xywh` [IIIF Presentation] [Media Fragments]; a Figma image paint can crop its image [Figma image paint] |

### Every layer

| Property | Model | Cite |
|---|---|---|
| identity | a stored id that never changes, through undo and redo | PSD `lyid` [PSD spec]; Figma node `id` [Figma nodes]; Krita layer `uuid` [Krita file] |
| `name` | string | PSD layer name [PSD spec]; Figma `name` [Figma nodes]; OpenRaster `name` [OpenRaster] |
| `visible` | bool; hiding a group hides everything in it | PSD visible flag [PSD spec]; Figma `visible` [Figma nodes]; SVG `display: none` hides descendants [SVG rendering] |
| `locked` | bool; a locked layer and everything in it take no edit but showing or hiding, and its own lock while no layer above it is locked | Figma `locked` [Figma node properties]; PSD lock settings [PSD spec]; "Locked layers can be shown or hidden" [Photoshop layers guide] |
| `opacity` | 0 to 1 | Figma `opacity` [Figma node properties]; OpenRaster `opacity` [OpenRaster] |
| `blend` | normal, multiply, screen, and the other standard modes; pass-through for groups | PSD blend keys [PSD spec]; Figma `BlendMode`, including `PASS_THROUGH` [Figma property types]; OpenRaster `composite-op` [OpenRaster] |
| `attributes` | see [section 3](#3-attributes) | |
| `children` | the layers inside it, held inside it, masks among them | an OpenRaster `stack` holds its stacks and layers [OpenRaster]; Krita writes a group's layers inside the group's element [Krita file]; an SVG `g` holds its children [SVG structure]; Figma returns each node's `children` inside it [Figma nodes] |

Children are drawn first to last, so the last child is on top, as SVG paints in
document order [SVG rendering]. Masks are skipped in drawing and apply in their
own order.

### Layer kinds

| Kind | Holds | Cite |
|---|---|---|
| `group` | child layers | PSD layer groups (`lsct`) [PSD spec]; SVG `g` [SVG structure]; OpenRaster nested `stack` [OpenRaster]; Krita group layers [Krita layers] |
| `image` | the content hash of an imported file, which the project keeps byte for byte | Photoshop exports an embedded smart object "in its original format" [Photoshop smart objects], and a PSD placed layer names its embedded file by unique ID [PSD spec]; a Figma image paint names its image by "the hash (id) of the image" [Figma image paint]; SVG `image` [SVG image] |
| `raster` | editable pixels | PSD pixel layers [PSD spec]; GIMP layers [GIMP XCF]; Krita paint layers [Krita layers] |
| `shape` | a path of open or closed subpaths, a fill rule, an optional fill, and an optional stroke | PSD shape layers: vector path, fill (`SoCo`), stroke (`vstk`), and fill rule [PSD spec]; SVG `path` [SVG paths]; Figma `VECTOR` [Figma nodes] |
| `text` | styled text in a frame | [below](#text) |
| `mask` | a mask component | [below](#masks) |
| `panel` | a panel of the page, holding what's in it | [section 2](#panels) |
| `balloon` | a balloon, holding its texts | [section 2](#balloons) |
| `block` | one text of the page: its source, translation, mask, and clean-up | [section 2](#blocks) |

A page, a group, and a panel hold any layers but masks, and a balloon holds
blocks and text layers. A group, an image, a raster, a shape, and a text can
also hold masks. A block and a mask hold nothing.

Each kind is placed the way its PSD record places it [PSD spec]:

- Text and image layers carry a `transform`, a 2D affine
  `[[a, b, c], [d, e, f]]`, like the PSD type layer transform
  `xx, xy, yx, yy, tx, ty`, a placed smart object's transform, and Figma
  `relativeTransform` [Figma node properties]. A block's source and translation
  each carry one too. A text's may add a third row `[g, h, i]` for a
  perspective, as Skia's matrix adds one to an affine [Skia matrix], dividing
  each mapped point by `g x + h y + i`; where that isn't positive lies past the
  horizon and draws nothing. Photoshop keeps such a map only on a smart
  object, as its `nonAffineTransform` corners [PSD spec], never on type, so a
  PSD writes a text in perspective as pixels.
- Rasters and masks sit at an integer `offset`, as a PSD layer record stores
  its bounds and Krita stores each layer's `x` and `y` [Krita file]. Moving
  one changes its offset and never resamples its pixels.
- A block's mask and clean-up start on the page's own grid, at no offset,
  because they line up with the background, and move as a raster does.
- Shapes and the outlines of panels and balloons are drawn in page
  coordinates, as PSD stores path points against the document size.
- Groups have no placement of their own, as PSD groups have none.

`transform_layer` puts one page-space map on a layer by its kind, as
Photoshop's Free Transform transforms an image, a shape, or a path by what it
is [Photoshop transform]: a text's, an image's, or a block's translation's
`transform` (its source's without one) is multiplied by it, and a shape's path
or an outline is mapped through it. Only a text takes a perspective, since only
its glyphs draw from outlines a perspective can bend; anything else fails on
one. A raster, a mask, and a block's clean-up or mask take only a whole-pixel
translation, since pixels never resample, and a group fails, having no
placement to change.

### Text

A text layer holds one text value, and so do a block's source and its
translation.

| Property | Model | Cite |
|---|---|---|
| `content` | rich text: spans in order, each a string with its character marks and its ruby; a plain string is one unmarked span | Figma `characterStyleOverrides` and `styleOverrideTable` [Figma nodes]; Clip Studio Paint colours selected letters [CSP text editing] |
| `ruby` | a span's: a string set small beside its characters, such as their reading; neighbouring spans with the same ruby are one base, which it's set over once, so one base can hold several styles | Clip Studio Paint's Reading string, which goes over a selected target string [CSP vertical text]; InDesign's `rubyString`, on characters and not on a character style [InDesign characters] [InDesign character styles] |
| `orientation` | a character key: how characters stand in a vertical column, `mixed` (Latin letters and digits sideways and the rest upright, a single Latin letter or a word of capitals and digits on its own upright, a number of one or two digits and two or three `!` and `?` in one cell), `upright`, `sideways`, or `tate_chu_yoko`, side by side in one upright cell; horizontal text has no use for it | CSS `text-orientation` and `text-combine-upright: all` [CSS writing modes]; Clip Studio Paint's TateChuYoko on the selected text [CSP font]; Photoshop's Tate-Chu-Yoko and Standard Vertical Roman Alignment [Photoshop Asian type]; InDesign's `tatechuyoko`, on characters and character styles [InDesign characters] [InDesign character styles] |
| `emphasis` | a character key: the mark set beside each character, `none` or one of CSS's five shapes, filled or open: `dot`, `circle`, `double_circle`, `triangle`, and `sesame`, and `open_dot` and so on | CSS `text-emphasis-style` [CSS text decoration]; InDesign's Kenten, one list of marks, on characters and character styles [InDesign kenten] [InDesign character styles] |
| `tracking` | a character key: the space after each character, in thousandths of an em, negative to set them closer | Photoshop's tracking, which a negative value sets closer [Photoshop leading], and a PSD type layer stores in thousandths of an em [PSD spec]; CSS `letter-spacing` [CSS letter-spacing] |
| `style` | the layer-wide character and paragraph values | Figma `TypeStyle` on the node [Figma property types]; Photoshop formats "selected characters or an entire type layer" [Photoshop characters] |
| `frame` | none (point text), a box (paragraph text), or a closed path that the text fills; a box or path frame also has a `fit` and an `anchor` | Photoshop point type, paragraph type [Photoshop type], and text inside a shape [Photoshop text in shapes]; Figma `textAutoResize` `WIDTH_AND_HEIGHT` and `NONE` [Figma text resize]; Clip Studio Paint point text and text boxes [CSP text] and balloon text [CSP balloons] |
| `fit` | `shrink` (the default): text that would overflow shrinks just enough to fit, down to half its set size, and past that it overflows; `none`: the set size always; `grow`, for a box only: the box keeps its inline size, and its block size follows the text, growing away from its `anchor`; `best`: the text grows or shrinks to the largest size the frame holds, shrinking as `shrink` does down to half its set size and then on until it fits | PowerPoint shrinks placeholder text "as you type" by default, and with fitting stopped the text "will overfill the box" [PowerPoint placeholders] [PowerPoint autofit]; Google Slides "Shrink text on overflow" and "Resize shape to fit text" [Google Slides fitting]; Keynote fits text to most text boxes by default [Keynote autosize]; Figma `HEIGHT` [Figma text resize]; InDesign Auto-Size [InDesign auto-size]; a SwiftUI minimum scale factor of 0.5 draws text "as small as half" [SwiftUI minimum scale]; Publisher's Best Fit shrinks or grows text to fill its box [Publisher copyfitting] |
| `anchor` | where the lines sit in a box or path frame along the block axis: `start` (the default), `center`, or `end` | OOXML `anchor`, top when omitted [OOXML anchor]; Figma vertical alignment [Figma text properties]; InDesign vertical justification, Top by default [InDesign alignment]; Clip Studio Paint Position in frame [CSP text frame]; CSS `align-content` on block containers [CSS align] |
| `direction` | horizontal or vertical | Clip Studio Paint Text Direction [CSP vertical text] |
| `language` | one BCP 47 tag; `und` when undetermined | SVG `systemLanguage` [SVG structure]; C2PA `sourceLanguage` and `targetLanguage` [C2PA actions] |

The character keys are font family, weight, italic, size, fill colour, stroke
colour, stroke width, orientation, emphasis, and tracking. Each is both a `style` key and a mark key, and a mark
wins over `style` for its span. Alignment is a paragraph key that lives only in
`style` and applies to the whole text, like `textAlignHorizontal` in a Figma
node's `TypeStyle` [Figma property types]. Its values are `start`, `center`,
`end`, and `justify`, as in CSS `text-align`, where start and end follow the
writing direction [CSS text], so one value serves horizontal and vertical
text. `line_height` is the other paragraph key: a multiple of each line's
largest size, as a unitless CSS `line-height` is [CSS line-height] and Clip
Studio Paint's line space can be "a percentage of the character size" [CSP text
frame]. Photoshop's leading [Photoshop leading] and Figma's line height [Figma
text properties] are the same setting; manga letterers set it tighter than
Photoshop's 120% Auto, at the size or 1 pt more, so dialogue reads evenly
[Manga balloon basics]. `kernel` is the third key only `style` holds: the kind
of face a text is lettered in, as its source's was, since Japanese editors set
each kind of line in its own kind of face [Manga font kinds], and as InDesign
applies a named character style to text [InDesign characters]. Its values are
the 19 kernels font detection reads, as Morisawa, Founder, and DynaComware
classify their faces [YuzuMarker kernels], grouped by look so Settings sets a
group at once: `mincho` with `fangsong`, `kaisho`, and `textbook`; `brush` with
the calligraphic hands, `gyosho`, `gyokai`, `sosho`, `reisho`, `tensho`,
`kointai`, and `weibei`; `design` with `pop` and `decorative`; and `antique`,
`gothic`, `rounded`, and `handwriting` alone. A kernel's face, for the script
of the text's language, gives the family, weight, and italic that the text's
`style` and marks leave out; the face is the project's `meta.styles` for that
kernel and script, and what it leaves out is `antique`'s,
as is a text's with no kernel. Styling with
no characters selected writes `style` and
drops that key's marks, so every character takes it, as Photoshop styles a
selected type layer [Photoshop type]; styling selected characters writes marks.
A typed character takes the marks of the one before it, or the first one's at
the start, as typing does in an editor, and spans whose marks end up alike
join.

Weight and italic are what a text asks for, whether or not its family has such
a face. One it lacks is faked, as CSS synthesizes faces [CSS font synthesis] and
as Photoshop's Bold and Italic shortcuts set Faux Bold and Faux Italic in a font
without the style [Photoshop type shortcuts], so a text keeps both when its font
changes. Clip Studio Paint's Bold and Italic are styles of the text too, apart
from its font [CSP font].

A ruby reads its base, so it's no style: a character typed inside a base is part
of it, and one typed at its edge isn't. Typing out some of a base leaves its ruby
on the rest, one reworded loses it, as a translation rerun rewords a text, and one
given a ruby on only some of its characters loses its own on the rest. White space
at a base's ends has no ruby. Ruby has no size or place of its own: it's half its base's size,
over a line or on the right of a column, as JLREQ sets it in principle [JLREQ].

Orientation and emphasis are styles, unlike ruby, as Photoshop keeps
tate-chu-yoko in a style run [Photoshop Asian type] and InDesign's character
styles hold tate-chu-yoko and kenten [InDesign character styles], so a character
typed beside marked ones takes their marks. `mixed` and `none` are values of
their own, so a mark can undo a text's style, as `italic: false` does. An
emphasis mark has no size or place of its own: it's half its character's size,
over a line, on the right of a column, or under a Chinese line, as CSS prefers
by language, and past a ruby on its side [CSS text decoration].

A text holds its own values. Only a kernel's face is shared, and only its
family, weight, and italic: nothing else is, because a balloon's text length and
size differ from its neighbours', so no one style fits them all.

A size is the size a text is set at. A `shrink` frame draws its spans smaller,
all at one scale, only while they would otherwise overflow, so dialogue keeps one
size across a page and shrinks only where a translation runs long:

- Manga lettering sets one dialogue size "in accordance with the original
  Japanese book" [Manga balloon basics], and the text stays "relatively the
  same size across balloons, despite the different lengths of text and sizes of
  balloons" [Search and Destroy letters].
- A smaller font is a last resort, used "only a few instances, at most" in a
  300-page volume, because it "alters the author's chosen balance of word and
  image" [Manga translation II]. Comic speech is one size, and a change of size
  means a shout or a whisper [Comics Kingdom].
- A translation fills a region its source laid out, the way content fills a
  slide placeholder, so `shrink` is the default.

So a set size comes from the source text, not from the balloon, and the
balloon only bounds it. A translation is the exception: its length differs from
its source's, so it's written `best` and takes the size its room holds, as
Publisher's Best Fit fills a box [Publisher copyfitting], and where that's under
the page's size its room gives way first: its balloon's margin, or its frame
outside one. Typing a size gives it one again, drawn at
that size, so it turns the fitting off with `none`, as Photoshop and Clip Studio
Paint draw a text at the size it's set [Photoshop type] [CSP text]: two texts
set alike look alike, and one too long for its frame runs past it until the
frame is resized. Start and end on the block axis follow the writing
direction, as `align` does: top and bottom for horizontal text, right and left
for vertical text.

SVG 2 dropped text inside shapes in 2026 because no renderer implemented it
[SVG text inside shapes dropped], so the closed-path frame follows Photoshop and
Clip Studio Paint.

### Masks

| Property | Model | Cite |
|---|---|---|
| place | among the children of the layer it limits; a layer can have several | Krita masks are child nodes of a layer [Krita layers]; a Lightroom mask is made of several components [Lightroom masking] |
| `mode` | add, subtract, or intersect, applied in order | Lightroom's Add, Subtract, and Intersect [Lightroom masking]; CSS `mask-composite` [CSS masking] |
| start | a layer without masks shows whole; components apply to an empty mask when the first one adds, and to a full mask otherwise | a Lightroom mask starts from its first component [Lightroom masking]; a PSD layer mask has a default colour of 0 or 255 [PSD spec] |
| drawing | never drawn and outside the draw order; a group's masks limit the group's composite | Krita masks filter their parent [Krita layers]; a PSD group carries a layer mask like any layer [PSD spec] |
| content | 8-bit grey pixels at an integer offset; there are no path masks | a Photoshop and a Clip Studio Paint layer mask is grey pixels [PSD spec] [CSP layer masks]; Krita's transparency mask is pixels [Krita layers]; Photoshop's vector mask has no Clip Studio Paint counterpart [CSP layer masks] |
| PSD export | the components merge into the layer's one mask | a PSD layer has one user mask and one vector mask [PSD spec]; a GIMP layer has one mask [GIMP XCF] |

Masks take `name` and `visible` from the common properties. A block's mask is
its own field, not a mask layer ([Blocks](#blocks)).

### Stored values

| Value | Model | Cite |
|---|---|---|
| raster pixels | 8-bit RGBA in 64×64 tiles keyed by tile position, each compressed with zlib on its own; only tiles holding pixels are stored | GIMP stores 64-pixel tiles, each compressed on its own, zlib being one option [GIMP XCF]; Krita stores 64×64 tiles, each recorded with its x and y [Krita tiles] |
| where pixels live | in the page, under the id of the layer that owns them, apart from its own properties: a raster, a mask, or a block's mask or clean-up, each with one picture | a PSD layer record lists its channels by ID, its user mask being channel -2 [PSD spec]; an OpenRaster layer names its pixel file in `src` [OpenRaster]; a Krita layer names its pixel data file [Krita file] |
| mask pixels | 8-bit grey, tiled and kept like raster pixels | a PSD user mask is one 8-bit channel [PSD spec] |
| path | SVG path data | SVG [SVG paths] |
| colour | sRGB r, g, b, and a, each a float from 0 to 1 (`color::AlphaColor<Srgb>`) | Figma `Color` has r, g, b, and a, each "between 0 and 1" [Figma property types] |

### Writes

Every layer holds only its values, whoever wrote them, so reading is direct and
the same on every layer. A write replaces the values it writes, and the last
writer wins: a model's run replaces the user's change, the user's change
replaces a model's value, and undo is the way back. Pixels are written the same
way, so a rerun replaces your painting.

- Figma resolves two writers to one property the same way: "the document will
  just end up with the last value that was sent to the server" [Figma
  multiplayer].
- Photoshop's Content-Aware Fill can send its result to the "Current Layer"
  instead of a new one, over what's there [Photoshop Content-Aware Fill].

Which fields a run writes, whether it leaves alone what the user changed, and
whether it removes a layer it no longer produces are the workflow's choices. The
scene enforces none of them.

### Duplicates

A duplicate copies the layer with everything inside it, its pixels, its text,
and its attributes.

- An image copy names the same file, which is never edited, so its bytes are
  kept once, as Clip Studio Paint keeps duplicated file object layers linked to
  the same file [CSP file objects].
- The copy keeps its name. Photoshop and Clip Studio Paint add "copy"
  [Photoshop Smart Object copies] [CSP layers]; the app does that in the same
  edit, because the word is translated.

## 2. Manga kinds

Three kinds hold the parts of a manga page. Panels and balloons follow Clip
Studio Paint's frame border folders [CSP frames] and balloons [CSP balloons]. A
block holds one text the way a document-analysis format records a text region
[PAGE-XML], a translation file pairs a source with its target [XLIFF], and
Photoshop keeps a fill on its own layer with its mask [Photoshop combine
variations].

### Panels

| Property | Model | Cite |
|---|---|---|
| `outline` | a closed path in page coordinates | a Clip Studio Paint frame is an outline edited with the Object tool, and transforming it leaves the layers in its folder as they are [CSP frames] |
| children | what's read in it, drawn where they are, so a balloon or a text that crosses the outline stays in it; nothing is clipped | an ordinary Clip Studio Paint layer folder draws its layers where they are [CSP layers], where a frame border folder shows "only the areas within the frame" [CSP frames] |
| border | never drawn, because the background already shows it; a new border is drawn as a shape | turning off Draw border leaves the frame lines invisible [CSP frames] |

### Balloons

| Property | Model | Cite |
|---|---|---|
| `outline` | a closed path in page coordinates | a Clip Studio Paint balloon's outline has control points, edited as on vector layers [CSP balloons] |
| children | blocks and text layers, several to a balloon | Clip Studio Paint adds several texts to one balloon layer [CSP text tool] |
| drawing | the outline is never drawn or filled, because the background already shows it; only its children draw, and a new balloon is drawn as a shape | a Clip Studio Paint balloon has a line and a fill colour [CSP balloons] |

### Blocks

| Property | Model | Cite |
|---|---|---|
| place | in its balloon, or free: in its panel, or on the page outside every panel | Clip Studio Paint's Text tool adds text wherever you click on the canvas, and a balloon drawn over it later turns its text layer into a balloon layer [CSP text] [CSP balloons] |
| `role` | `text` (the default), or `sfx` for a sound effect | a PAGE-XML text region's `type` gives "the nature of the text" [PAGE-XML]; manga lettering treats sound effects as a craft of their own, apart from typesetting [Search and Destroy letters] |
| `source` | the original text, never drawn: one [text](#text) value whose frame is a box or a closed path, never a point, with its tilt as its `transform` | a PAGE-XML text region has a polygon outline, an `orientation` for its skew, its text, a `readingDirection`, and a `primaryLanguage` [PAGE-XML]; an XLIFF segment's source and target share one content model [XLIFF]; Acrobat's OCR keeps the scan and places invisible text over it [Acrobat OCR] |
| `translation` | none, or one [text](#text) value, drawn | an XLIFF segment holds one source followed by zero or one target [XLIFF] |
| `mask` | a mask layer of its own: where the source's glyphs are; hidden, it stops limiting the clean-up | a Generative Fill result's layer mask [Photoshop combine variations]; a PSD user mask is one 8-bit channel [PSD spec]; Clip Studio Paint's Enable Mask turns a layer mask off [CSP layer masks] |
| `cleanup` | a raster layer of its own, shown only inside the mask, under the translation; hidden or faded, it shows the original under it | Photoshop's Generative Fill puts each result on its own layer with a layer mask, and painting the mask black reveals what's under it [Photoshop combine variations] |

The mask and the clean-up have the values every layer has, and their own ids:
the editor shows and edits them as layers, a patch on the block reaches them, as
`{"cleanup": {"opacity": 0.4}}`, and painting takes their ids. A block draws its
clean-up through its mask, then its translation over it, and its `opacity` and
`blend` apply to the two together, as to a group.

A block is one text, so a balloon holding three texts holds three blocks, and
each is cleaned, translated, fixed, and removed on its own:

- Deleting a block deletes its clean-up with it, so the original shows again.
- Removing only its translation keeps its clean-up, so the area stays clean for
  new lettering.
- Painting its mask hides its clean-up there at once, so an over-reaching
  clean-up is fixed where it happened, without a rerun.
- A translation starts as its source without its words or its language,
  whether a text edit or a patch adds it, so new lettering lies where the
  original did.
- Each text gets its own translation, framed by its own room in its balloon, or
  by its source's frame when it's free, and filling it. Texts never flow from one frame into
  another, as Clip Studio Paint adds several texts to one balloon [CSP text
  tool], and Publisher fits text only in a box "not connected to other text
  boxes" [Publisher copyfitting].

These are fields of one layer, not children, so their types hold the rules: a
block always has one source, at most one translation, one mask, and one
clean-up, its mask and clean-up can't be dragged away from it or deleted on
their own, and no tool finds them by convention.

### PSD export

PSD has no panels, balloons, or blocks, so each exports as ordinary layers
[PSD spec]:

| Kind | Exports as |
|---|---|
| background | the bottom pixel layer |
| `panel` | a group whose vector mask is its outline |
| `balloon` | a group holding a hidden shape layer of its outline, then its texts |
| `block` | a group holding its clean-up as a pixel layer with its own name, visibility, opacity, and blend, whose layer mask is the block's mask while it's visible, its source as a hidden type layer, and its translation as a type layer |

## 3. Attributes

- **Shape.** Each layer has `attributes`: namespace, then key, then value, like
  Figma's `setSharedPluginData(namespace, key, value)` [Figma plugin data] and
  GIMP parasites, whose names start with their plug-in's name [GIMP
  parasites].
- **Values** are strings, numbers, arrays, or nested maps, as in Blender custom
  properties [Blender custom properties].
- **Writes.** Attributes are written like any other property, and the last
  writer wins.
- **Links.** The scene relates layers only by holding them: a block's balloon,
  when it has one, is its parent, and its translation is its own field. A workflow that needs
  another link names layers by id in its own namespace.
- **Rendering.** The renderer never reads attributes, so two documents that
  differ only in attributes look the same. They are data for tools, like
  Figma plugin data [Figma plugin data] and SVG `data-*` attributes [SVG
  structure].
- **Owners.** A namespace's owner reads its values into its own types and fails
  closed on a value it can't read, so bad data never reads as missing.
- **Unknown namespaces** are kept as they are, as GIMP saves persistent
  parasites [GIMP parasites]. Only core properties fail closed.

### Provenance

A model that writes a layer records what it did in the layer's `c2pa`
namespace, keyed by the step that ran it, such as `ocr` or `translation`: one
action, in C2PA's vocabulary [C2PA actions], with `action` (such as
`c2pa.created`, `c2pa.edited`, or `c2pa.translated`), `softwareAgent` (a name
and version), `digitalSourceType`, `parameters`, and `ingredients`.

- It's a record, not a rule. The scene never reads it, and nothing is refused or
  kept because of it.
- Several steps write one block, so each keeps its own action. A step writes it
  in the same edit as its results, so a rerun replaces it, whichever model ran,
  and the latest run wins.
- A `c2pa.translated` action carries `sourceLanguage` and `targetLanguage` in its
  parameters, as C2PA requires [C2PA actions]. An undetermined source language
  is `und`, BCP 47's tag for one.
- Because the vocabulary is C2PA's, an export can carry it as Content
  Credentials, as Photoshop records edits in a document and attaches them when
  it exports [Photoshop Content Credentials], and as Photoshop marks a
  Generative Fill result as a Generative Layer [Photoshop Generative Fill].

## 4. How the translation workflow uses it

The workflow writes the kinds above, so every tool finds a page's parts by kind.
Facts only the workflow reads, such as a detector's confidence, live in its
`koharu` namespace.

Layers are listed first to last, which is reading order, and the last is drawn
on top.

```text
Page              background: the scan     import
├── Panel         panel                    detection
│   ├── Balloon   balloon                  detection
│   │   ├── Text  block                    detection, or the box tool
│   │   └── Text  block
│   ├── SFX       block, sfx               free, in its panel
│   ├── Balloon   balloon                  crosses the border, read in this panel
│   │   └── Text  block
│   └── Text      block                    narration, free, in its panel
├── Panel         panel                    the next panel
└── Text          block                    free, read in no panel
```

### What each step writes

Every step runs on the pages or blocks it's given, and writes only its own
fields of them.

| Step | Reads | Writes |
|---|---|---|
| Import | the file | a page, its size, and its background |
| Detection | the background | a `panel` for each panel it finds; a `balloon` for each balloon, inside the panel it's read in, though it crosses the border, or on the page when it's read in none; a `block` for each text or sound effect, inside its balloon if it has one, else free in its panel or on the page, with its `role`, its source's frame, tilt, and direction, and its mask; all in reading order |
| OCR | the background inside each block's source frame | the source's `content` and `language` |
| Inpainting | the background, each block's mask, and its balloon's outline when it has one | the block's clean-up, only in the tiles it changes |
| Translation | the page's sources in reading order, for context, and in a balloon, the balloon's outline and its other texts | each given block's translation: `content` and `language`; its `frame`, its room in its balloon, with the margin its size needs, or its source's frame when it's free, as wide as its size needs, with `best` fit; `anchor` and `direction`; and its `kernel`, its source's as detection read it, with `weight` 700 when its source is heavier than the dialogue |

Each model also writes its `c2pa` action on the layers it wrote.

### Manual work

| You want to | You do | Which writes |
|---|---|---|
| Add a text detection missed | Draw a box on the page | a block in the balloon under the box, else free in the panel or on the page there, whose source frame and mask are the box. Paint the mask smaller to keep art |
| Read it | Run OCR on that block | its source's wording |
| Fix what OCR read | Edit the source in the Story panel | its source's wording |
| Translate again after a fix | Run translation on that block | its translation's wording, placed again in its room |
| Repair the scan outside every clean-up | Paint over it with the remove tool or the clone stamp | a raster under every other layer, which the repairs on a page share |
| Undo an over-reaching clean-up | Paint the block's mask, or clear its clean-up, and run inpainting on it again if needed | that block's clean-up only |
| Reletter a text | Delete its translation | the block keeps its clean-up, and its area stays clean |
| Drop a text entirely | Delete its block | its clean-up goes with it, so the original shows again |

### Rationale

- **A block is one text**, with its own mask and clean-up ([Blocks](#blocks)).
  A run on part of a page writes only the tiles it changes, so a block's
  clean-up stores its area, and from an edit model the context it was redrawn
  in, which hiding its mask shows.
- **Panels and balloons are kinds with their own outlines**, so a tool reads a
  balloon's outline from the balloon, and the texts in it are its children, as Clip Studio Paint keeps a balloon's texts in its balloon layer
  [CSP balloons].
- **A text needn't have a balloon or a panel.** Narration and sound effects are
  often free, so a block is free in its panel, or on the page outside every
  panel, as Clip Studio Paint's text needs no balloon [CSP text].
- **A panel doesn't clip its children.** The artwork is the scan, under every
  panel, so a panel holds only balloons and texts, and each stays in the panel
  it's read in, though it crosses the border, as an ordinary Clip Studio Paint
  layer folder draws its layers where they are [CSP layers]. Clipping, as a
  frame border folder does [CSP frames], would put a crossing balloon beside
  its panel, before or after all the panel holds, where its reading order is
  lost, and would cut a translation that runs past the border.
- **The background is the scan**, kept byte for byte, so clean-up lives in
  blocks, and hiding or deleting a block shows the original under it. A repair
  no block holds lies on a raster at the bottom of the page, under every text
  without drawing any layer out of its order.
- **Reading order is the tree's order.** Detection writes panels, balloons, and
  blocks in reading order, so a text sits among its panel's texts, and one read
  in no panel sits between the panels it's read between; since they rarely
  overlap, the order doesn't change what's drawn. Moving a layer moves it in
  reading order too.
- **Translation places a balloon's texts from its outline, and a free text from
  its source's frame**, and resizing the frame reflows the text, as resizing a
  Clip Studio Paint balloon moves its text [CSP balloons].
- **Translation stores its decisions, not their result:** the frame and its
  margin, the anchor, the direction, and `best` fit. The size a `best` or
  `shrink` frame draws at is worked out at each render, and PSD export writes
  the size it drew. PowerPoint caches its shrink as `fontScale` [OOXML autofit],
  but Koharu has one renderer, and a cached scale would go stale when a font
  loads.
- **Reruns find their fields by kind.** A translation rerun rewrites each given
  block's translation, its wording and its placement. Whether a rerun leaves alone what you changed is
  the workflow's choice ([Writes](#writes)).
- **Names** are written in the app's language, as the copy suffix is.

### How the app shows it

- **Layers panel:** the tree last to first, so the top row draws on top, as
  Photoshop's and Clip Studio Paint's layer palettes list the topmost layer
  first; the Story panel shows reading order. A block's row shows its clean-up
  and its mask, and painting goes to whichever is selected.
- **Story panel:** each page's shown blocks and texts in reading order, a
  block with its source's wording and its translation's, as Clip Studio Paint's
  Story Editor "shows all text on each page" in text fields, leaving out what
  isn't visible [CSP Story Editor]. Editing a row edits that layer; a text is
  deleted from the Layers panel or the canvas.
- **Agent tools** read a page as `get_page` answers it, its layers nested in
  reading order, and edit one block at a time by its id, its translation as plain
  text or as spans.

## 5. Editing

Every writer edits a project the same way: the editor, a model's run, and an
agent.

- **An edit is one step.** It carries its undo label and its changes, and it
  applies whole or not at all, so a failure leaves the project as it was. An
  edit that changes nothing adds no step.
- **A patch** is a JSON Merge Patch [RFC 7396] over a layer's values, read back
  into the layer's types, so a misspelt property or a value of the wrong shape
  fails and the layer stays as it was. A patch can't name a layer's id,
  children, kind, or attributes. A text's wording changes only through the text
  edits, a block's translation included; a block's source takes its wording
  from a patch, as OCR writes it.
- **History** lists every step's label, oldest first, and goes back or forward
  to any of them in one step, as selecting a state in Photoshop's History
  panel does. It keeps the 20 most recent steps, Photoshop's default, and lasts
  as long as the project is open, as closing a Photoshop document clears its
  states [Photoshop History panel].
- **A preview** is the project as an edit would leave it, without the edit:
  nothing is written and history gains no step, so a host can show a value as
  it's dragged and edit once it's let go.
- **No save.** Every edit is kept as it applies, so a project never has unsaved
  changes.
- **Changes.** Each edit, undo, and redo names the pages and layers it touched
  and the ones it made, so a view redraws only those and a new layer can be
  selected at once.
- **One file.** A project is one file, page images included, as Clip Studio
  Paint's `.clip` wraps its work in one [CSP file format], and one window has
  it open at a time.
- **Opening fails closed.** A value of the wrong shape, a misspelt property, an
  unknown kind, missing pixels, or a file that isn't a project fails to open,
  and the file is left as it was. The tree's rules, which kind holds which, are
  kept by the edits and not checked again.
- **Versioning.** The project `version` is a SemVer version [SemVer] and
  changes only when the core does. A new layer kind or core property raises the
  minor version, and a reader opens any version up to its own with the same
  major version, since an addition needs no decoder. Writing to an older file
  raises its version, so an older build refuses what it can't read as too new.
  What a version added to the tables, such as the project's `meta` column, an
  older file takes in that write's transaction, so one that fails leaves the
  file as it was, and reads as its default until then. A change that removes or redefines core data raises the major version, and
  once a release has written a version, the change ships an upgrade to it. The
  patch stays 0, since stored data has no bug fixes. A newer version, a
  pre-release, or unknown core data fails to open; unknown attributes never do.

## Sources

Read from October to December 2026.

- Adobe: [PSD spec], [Photoshop Background], [Photoshop type], [Photoshop
  characters], [Photoshop type shortcuts], [Photoshop text in shapes],
  [Photoshop smart objects],
  [Photoshop Smart Object copies], [Photoshop artboards], [Photoshop Generative
  Fill], [Photoshop Content-Aware Fill], [Photoshop Content Credentials],
  [Photoshop leading], [Photoshop History panel], [Photoshop combine
  variations], [Photoshop transform], [Photoshop layers guide],
  [Lightroom masking],
  [InDesign auto-size], [InDesign alignment], [InDesign characters], [InDesign
  character styles], [InDesign styles], [InDesign kenten], [Photoshop Asian
  type], [Acrobat OCR]
- Clip Studio Paint: [CSP pages], [CSP page size], [CSP layers], [CSP layer
  masks], [CSP file objects], [CSP text], [CSP text editing], [CSP vertical
  text], [CSP balloons], [CSP text frame], [CSP text tool], [CSP font], [CSP
  frames], [CSP Story Editor], [CSP file format]
- Figma: [Figma nodes], [Figma node properties], [Figma property types],
  [Figma image paint], [Figma text resize], [Figma text properties], [Figma
  plugin data], [Figma multiplayer]
- Microsoft: [PowerPoint placeholders], [PowerPoint autofit], [OOXML anchor],
  [OOXML autofit], [Publisher copyfitting]
- Google and Apple: [Google Slides fitting], [Google Docs styles], [Keynote
  autosize], [SwiftUI minimum scale]
- W3C: [SVG structure], [SVG rendering], [SVG paths], [SVG image], [SVG text
  inside shapes dropped], [Media Fragments], [CSS masking], [CSS text], [CSS
  letter-spacing], [CSS align], [CSS line-height], [CSS font synthesis], [CSS
  writing modes], [CSS text decoration], [JLREQ]
- Document and translation formats: [PAGE-XML], [XLIFF]
- Lettering and manga translation: [Comics Kingdom], [Manga balloon basics],
  [Search and Destroy letters], [Manga translation II], [Manga font kinds],
  [YuzuMarker kernels]
- Others: [IIIF Presentation], [OpenRaster], [Krita layers], [Krita file], [Krita tiles], [GIMP
  XCF], [GIMP parasites], [Blender custom properties], [C2PA actions],
  [SemVer], [RFC 7396], [MBTiles], [Skia matrix]

[PSD spec]: https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/
[Photoshop Background]: https://web.archive.org/web/20241224024227/https://helpx.adobe.com/photoshop/using/layer-basics.html
[Photoshop type]: https://helpx.adobe.com/photoshop/desktop/text-typography/type-layers-creation/type-layers-in-photoshop.html
[Photoshop characters]: https://helpx.adobe.com/photoshop/desktop/text-typography/characters-glyphs/format-characters.html
[Photoshop type shortcuts]: https://jkost.com/blog/2020/09/30-tips-tricks-and-shortcuts-for-working-with-type-in-photoshop.html
[Photoshop text in shapes]: https://helpx.adobe.com/photoshop/desktop/text-typography/text-on-paths-shapes/add-text-along-paths-or-inside-shapes.html
[Photoshop smart objects]: https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/export-the-contents-of-an-embedded-smart-object.html
[Photoshop Smart Object copies]: https://helpx.adobe.com/photoshop/desktop/create-manage-layers/smart-objects/duplicate-an-embedded-smart-object.html
[Photoshop artboards]: https://helpx.adobe.com/photoshop/desktop/create-manage-layers/layout-design-tools/get-started-artboards.html
[Photoshop Generative Fill]: https://helpx.adobe.com/photoshop/desktop/create-open-import-images/create-images/edit-images-with-generative-fill.html
[Photoshop Content-Aware Fill]: https://helpx.adobe.com/photoshop/desktop/repair-retouch/remove-objects-fill-space/adjust-content-aware-fill-settings.html
[Photoshop Content Credentials]: https://helpx.adobe.com/photoshop/desktop/save-and-export/metadata-content-credentials/use-content-credentials.html
[Lightroom masking]: https://helpx.adobe.com/lightroom-classic/desktop/process-and-develop-photos/masking.html
[InDesign auto-size]: https://web.archive.org/web/20260209035437/https://helpx.adobe.com/indesign/using/text-frame-fitting.html
[InDesign alignment]: https://helpx.adobe.com/indesign/using/aligning-text.html
[InDesign characters]: https://developer.adobe.com/indesign/dom/api/c/Character/
[InDesign character styles]: https://developer.adobe.com/indesign/dom/api/c/CharacterStyle/
[InDesign styles]: https://helpx.adobe.com/sg/indesign/using/paragraph-character-styles.html
[InDesign kenten]: https://helpx.adobe.com/indesign/desktop/language-and-proofing/chinese-japanese-and-korean/apply-kenten-to-text.html
[Photoshop Asian type]: https://helpx.adobe.com/photoshop-elements/using/asian-type.html
[Google Docs styles]: https://support.google.com/docs/answer/1663349
[Photoshop transform]: https://helpx.adobe.com/photoshop/using/free-transformations-images-shapes-paths.html
[Photoshop leading]: https://helpx.adobe.com/photoshop/desktop/text-typography/characters-glyphs/adjust-line-and-character-spacing.html
[Photoshop History panel]: https://helpx.adobe.com/photoshop/desktop/get-started/set-up-toolbars-panels/history-panel-overview.html
[Photoshop layers guide]: https://digitalliteracy.blogs.wesleyan.edu/files/2018/08/PS-How-to-use-layers-2018.pdf
[CSP pages]: https://help.clip-studio.com/en-us/manual_en/570_pages/Management_Files_and_Page_Files.htm
[CSP page size]: https://help.clip-studio.com/en-us/manual_en/210_file/Change_canvas_size_and_settings.htm
[CSP layers]: https://help.clip-studio.com/en-us/manual_en/180_layers/Basic_operations.htm
[CSP layer masks]: https://help.clip-studio.com/en-us/manual_en/180_layers/Layer_masks.htm
[CSP file objects]: https://tips.clip-studio.com/en-us/articles/1564
[CSP text]: https://help.clip-studio.com/en-us/manual_en/480_text/Adding_text.htm
[CSP text editing]: https://help.clip-studio.com/en-us/manual_en/480_text/Editing_text.htm
[CSP vertical text]: https://help.clip-studio.com/en-us/manual_en/480_text/Vertical_text_and_readings.htm
[CSP balloons]: https://help.clip-studio.com/en-us/manual_en/540_comic/Balloons.htm
[CSP text frame]: https://help.clip-studio.com/en-us/manual_en/810_subtools/L.htm
[CSP text tool]: https://help.clip-studio.com/en-us/manual_en/810_subtools/E.htm
[CSP font]: https://www.clip-studio.com/site/gd_en/csp/toolguide/csp_toolguide/100_reference/Font.htm
[CSP frames]: https://help.clip-studio.com/en-us/manual_en/540_comic/Frames_and_Panels.htm
[CSP Story Editor]: https://help.clip-studio.com/en-us/manual_en/570_pages/Use_Story_Editor.htm
[CSP file format]: https://docs.rs/crate/csp-format/latest/source/src/lib.rs
[Acrobat OCR]: https://helpx.adobe.com/au/acrobat/desktop/create-documents/scan-documents-to-pdfs/recognize-text.html
[Photoshop combine variations]: https://www.adobe.com/learn/photoshop/web/combine-variations-generative-fill
[OOXML autofit]: https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.normalautofit?view=openxml-2.16.0
[Figma nodes]: https://developers.figma.com/docs/rest-api/file-node-types/
[Figma node properties]: https://developers.figma.com/docs/plugins/api/node-properties/
[Figma property types]: https://developers.figma.com/docs/rest-api/file-property-types/
[Figma image paint]: https://developers.figma.com/docs/plugins/api/Paint/
[Figma text resize]: https://developers.figma.com/docs/plugins/api/properties/TextNode-textautoresize/
[Figma text properties]: https://help.figma.com/hc/en-us/articles/360039956634-Explore-text-properties
[PowerPoint placeholders]: https://support.microsoft.com/en-gb/powerpoint/add-text-to-a-slide
[PowerPoint autofit]: https://support.microsoft.com/en-us/powerpoint/split-body-text-between-two-slides
[OOXML anchor]: https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.bodyproperties.anchor
[Publisher copyfitting]: https://support.microsoft.com/en-au/publisher/turn-on-and-off-automatic-copyfitting
[Google Slides fitting]: https://support.google.com/docs/answer/10364036
[Keynote autosize]: https://support.apple.com/guide/keynote/change-the-font-or-font-size-tane1c9a464f/mac
[SwiftUI minimum scale]: https://developer.apple.com/documentation/swiftui/view/minimumscalefactor(_:)
[Figma plugin data]: https://developers.figma.com/docs/plugins/api/properties/nodes-setsharedplugindata/
[Figma multiplayer]: https://www.figma.com/blog/how-figmas-multiplayer-technology-works/
[SVG structure]: https://www.w3.org/TR/SVG2/struct.html
[SVG rendering]: https://www.w3.org/TR/SVG2/render.html
[SVG paths]: https://www.w3.org/TR/SVG2/paths.html
[SVG image]: https://www.w3.org/TR/SVG2/embedded.html#ImageElement
[SVG text inside shapes dropped]: https://github.com/w3c/svgwg/issues/1067
[Media Fragments]: https://www.w3.org/TR/media-frags/#naming-space
[CSS masking]: https://www.w3.org/TR/css-masking-1/#the-mask-composite
[CSS text]: https://www.w3.org/TR/css-text-3/#text-align-property
[CSS letter-spacing]: https://www.w3.org/TR/css-text-3/#letter-spacing-property
[CSS align]: https://www.w3.org/TR/css-align-3/#distribution-block
[CSS font synthesis]: https://www.w3.org/TR/css-fonts-4/#font-synthesis-intro
[CSS line-height]: https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/line-height
[CSS writing modes]: https://www.w3.org/TR/css-writing-modes-4/
[CSS text decoration]: https://www.w3.org/TR/css-text-decor-3/#emphasis-marks
[JLREQ]: https://www.w3.org/TR/jlreq/
[PAGE-XML]: https://www.primaresearch.org/schema/PAGE/gts/pagecontent/2019-07-15/pagecontent.xsd
[XLIFF]: https://docs.oasis-open.org/xliff/xliff-core/v2.1/os/xliff-core-v2.1-os.html#segment
[Comics Kingdom]: https://comicskingdom.com/trending/blog/2024/07/22/do-you-speak-comics-part-2-balloons-and-bubbles
[Manga balloon basics]: https://www.linkedin.com/pulse/manga-lettering-balloon-basics-phil-christie
[Search and Destroy letters]: https://yattatachi.com/the-manga-letters-search-and-destroy
[Manga font kinds]: https://manga.jp.net/knowhow/150924font/
[YuzuMarker kernels]: https://huggingface.co/mayocream/yuzumarker-fontdetection/tree/c58f09e7151904f5b6d3f1e6c5678558a16d5ea9
[Manga translation II]: https://wordswithoutborders.org/read/article/2009-02/manga-translation-only-poets-need-apply-part-ii/
[IIIF Presentation]: https://iiif.io/api/presentation/3.0/#57-annotation
[OpenRaster]: https://www.openraster.org/baseline/layer-stack-spec.html
[MBTiles]: https://github.com/mapbox/mbtiles-spec/blob/682fed797a346a41cecf123484f3f214f05b5b57/1.3/spec.md#metadata
[Skia matrix]: https://api.skia.org/classSkMatrix.html
[Krita layers]: https://docs.krita.org/en/reference_manual/layers_and_masks.html
[Krita file]: https://invent.kde.org/graphics/krita/-/blob/master/plugins/impex/libkra/kis_kra_savexml_visitor.cpp
[Krita tiles]: https://invent.kde.org/graphics/krita/-/blob/master/libs/image/tiles3/swap/kis_tile_compressor_2.cpp
[GIMP XCF]: https://developer.gimp.org/core/standards/xcf/
[GIMP parasites]: https://developer.gimp.org/core/specifications/parasites/
[Blender custom properties]: https://docs.blender.org/manual/en/latest/files/custom_properties.html
[C2PA actions]: https://spec.c2pa.org/specifications/specifications/2.2/specs/C2PA_Specification.html#_actions
[SemVer]: https://semver.org/spec/v2.0.0.html
[RFC 7396]: https://www.rfc-editor.org/rfc/rfc7396
