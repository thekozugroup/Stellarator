# Design system

## Overview

An Operate tool, used in short glances during long runs. Quiet chrome, color on data, large type
for the one fact a screen answers. Light and dark themes follow the system setting; both are
designed, neither is an inversion.

The system is taken from the owner's reference boards (2026-11): Inter with Roboto Mono, an ink
near-black, neutral grays, a periwinkle accent with coral and green as signal colors, generous
radii, tone-separated surfaces without borders, mono for timestamps, IDs and axis labels, and
pixelated gradient fields as the brand texture. Where the boards and the earlier macOS work meet,
the window and its sidebar follow macOS 26 and every nested corner is concentric with the window.

Identity elements:

- The mark: a five-lobed ring (a stellarator's plasma cross-section), drawn as one simple, bold,
  monochrome shape in ink or white, never in a tile or card. The app icon is styled like a stock
  macOS 26 app: a two-color gradient with the mark in white frosted glass, no texture.
- The pixel field (Plasma): a coarse grid of square cells stepping through two or three palette
  colors with a little ordered dither, like a low-resolution image of plasma. It is the only
  texture in the product. It appears on the tiles that stand for endpoints and prompt sets, in empty
  states and behind the README screenshots. Never behind text, never as a page background and
  never on the app icon or the mark.
- The signature element: on a run, throughput (tokens per second) drawn over the seqs setting as a
  step line, so the effect of changing concurrency is visible. Beside it, the sequences in flight
  as a log: mono time, a colored state word, the prompt.
- Trade words in labels: seqs, thinking trace, truncated, chosen, rejected.

Platform: the layout follows macOS 26 and iOS 26 (Apple HIG): a floating sidebar, a toolbar per
screen, a floating tab bar on phones, iOS metrics on touch. Floating chrome uses a tinted frosted
material in the manner of Android 17's blurred surfaces, opaque enough to read over anything
(Materials). The same UI runs in the macOS app, in a browser on any desktop, and on phones.

## Color

Tokens live in `app/theme.json` (OKLCH there, named without the `--`; hex here for reading). The
app reads them with `theme::token("muted")` (`app/src/theme`). Components use the roles, never raw
values.

| Role | Token | Light | Dark | Use |
| --- | --- | --- | --- | --- |
| Ground | `--background` | `#ffffff` | `#0b0b0b` | the window and page |
| Shell | `--sidebar` | `#f5f5f6` | `#141414` | the floating sidebar panel |
| Surface | `--muted` | `#f4f4f5` | `#171717` | cards, tiles, wells, table header band, filled fields |
| Raised | `--secondary` | `#ececee` | `#232323` | secondary buttons, chips, segmented track |
| Highlight | `--accent` | `#ececee` | `#262626` | hovered and highlighted rows and menu items, the selected sidebar row |
| Popover | `--popover` | `#ffffff` | `#1c1c1c` | menus, popovers, dialogs, sheets (under the material) |
| Ink | `--foreground` | `#0b1515` | `#f4f4f4` | text and strong marks; light ink is near-black with a teal cast |
| Muted ink | `--muted-foreground` | `#5e5e5e` | `#9a9a9a` | secondary text, at least 4.5:1 on ground, surface and raised |
| Hairline | `--border` | `#e7e7e9` | `#242424` | dividers and the toolbar edge; decorative only |
| Control border | `--input` | `#878787` | `#6c6c6c` | the outline of a text field, at least 3:1 on the ground and on cards |
| Primary | `--primary` | `#0b1515` | `#f4f4f4` | the one primary button per view (ink, inverse ink in dark) |
| Accent | `--periwinkle` | `#5566dc` | `#a1b5f8` | the main data series, progress, focus ring, one control per screen |
| Accent tint | `--periwinkle-tint` | `#e3e8fd` | `#232843` | fill behind accent text and the selected chip |
| Accent ink | `--periwinkle-ink` | `#3c4ab8` | `#c3cffb` | accent-colored text on ground or tint |
| Coral | `--coral` | `#e8703f` | `#fc885e` | attention: paused, truncated, warnings, a second series |
| Green | `--positive` | `#2f9e4f` | `#9ed49c` | running, live, answering, success |
| Red | `--destructive` | `#d83a34` | `#f0706a` | failures and destructive actions |

Each signal color has a `-tint` (its fill behind text: 12% of the color over the ground in light,
16% in dark) and an `-ink` (its text color: at least 4.5:1 on the ground and on its tint). Charts
use `--chart-1` (periwinkle), `--chart-2` (gray), `--chart-3` (coral), `--chart-4` (green),
`--chart-5` (red) and `--chart-grid`.

Rules:

- One accent, periwinkle, on data: the throughput line, progress fills, the chosen response, the
  focus ring, and one control per screen (the seqs input on a run). The primary button is ink.
- Coral and green are signals, not decoration: each marks a state that the word beside it names.
  Red only on the failing fact.
- One neutral family (zero chroma). The light ink carries a slight teal cast; nothing else does.
- Selection and highlight are neutral (`--accent`), never periwinkle.
- Surfaces are separated by tone, not borders: a card is `--muted` on `--background` with no
  border and no shadow. Hairlines only divide rows and edge the toolbar.
- No gradients except the pixel field. No gradient text, glows or colored shadows.

## Materials

Floating chrome is a frosted, tinted material, in the manner of Android 17's blurred surfaces: a
strong blur behind a mostly opaque fill that carries a faint tint. It is not clear glass and it
does not refract. The materials are `app/src/ui/material.rs`; their tokens are in `app/theme.json`.

| Utility | Fill | Blur | Used on |
| --- | --- | --- | --- |
| `material-bar` | `--material-tint` at 89% (93% in dark) | 30 px, saturate 180% | the toolbar once content scrolls under it, the phone tab bar, sticky section bars and bottom action bars |
| `material-thick` | `--popover` with a quarter of `--material-tint`, at 90% (93% in dark) | 40 px, saturate 180% | menus, pop-up lists, popovers, info tips, tooltips, the chart readout, dialogs, alerts, sheets, toasts |
| `material-float` | none | none | a floating panel's 1 px edge (`--material-edge`) and shadow (`--material-shadow`) |

- `--material-tint` is the ground with 8% periwinkle (light) or the shell with 10% periwinkle
  (dark): the tonal cast that ties the materials to the accent. Mix colors in oklab (`color-mix(in
  oklab, …)`): in oklch the achromatic grays pull the hue toward 0 and tints turn pink. A bar that belongs to a
  state sets it to that state's color at the same strength (a toast for a failure: red; the
  preference review bar: periwinkle at 10%).
- The fills keep `--muted-foreground` at 4.5:1 over pure black (light theme) and pure white (dark
  theme) behind the material. Do not lower them.
- Materials go only on chrome that floats over content. Never on cards or rows inside a page.
- The toolbar is transparent at rest (it shows the page). Once the page scrolls by 1 px or more,
  `material-bar` and a 1 px `--border` edge fade in over 200 ms.
- Overlays dim the page with a flat scrim (black 32% light, 56% dark); the dialog on it is
  `material-thick`.
- Fallbacks, all opaque (fill at 100%, no blur): no `backdrop-filter` support, Reduce
  Transparency, Increase Contrast (which also raises `--material-edge` to 3:1). Forced colors: a
  1 px `CanvasText` outline on floating panels.

## Typography

| Family | Stack | Job |
| --- | --- | --- |
| Inter | `'Inter Variable', Inter, ui-sans-serif, system-ui, sans-serif`, optical sizing on | every word of interface text |
| Roboto Mono | `'Roboto Mono Variable', 'Roboto Mono', ui-monospace, Menlo, monospace`, slashed zero | IDs, model names, keys, file names, timestamps, durations in logs, chart axes, data tags |

Both ship with the app (`@fontsource-variable/*`), so every platform renders the same.

Sizes follow the input (Density): pointer-fine is a mouse or trackpad, touch is everything else.

| Role | Family | Pointer-fine | Touch | Weight | Line height | Tracking |
| --- | --- | --- | --- | --- | --- | --- |
| Display (a detail screen's title, the phone large title) | Inter | 32 px | 28 px | 600 | 1.1 | -0.03em |
| Figure (the answer number) | Inter | 28 px | 28 px | 600 | 1.1 | -0.03em, tabular |
| Toolbar title, breadcrumb, section heading (`text-base`) | Inter | 15 px | 17 px (toolbar), 16 px | 600 (parents 500) | 20 px | -0.011em |
| Body, controls (`text-sm`) | Inter | 13 px | 14 px | 400, 500 on buttons | 18 / 20 px | -0.003em |
| Meta, table headers (`text-xs`) | Inter | 12 px | 12 px | 400 | 16 px | 0 |
| Data (`font-mono`) | Roboto Mono | 12 px | 12 px | 400 | 16 px | 0 |
| Data tag and axis (`label-mono`) | Roboto Mono | 12 px | 12 px | 400, uppercase | 16 px | 0.04em |

Rules:

- Sentence case for all interface text. Uppercase only in `label-mono`: chart axis labels, a
  chart's inline flag ("+32% THROUGHPUT"), and data tags beside a value ("FASTEST"). Never as an
  eyebrow above a heading.
- Tabular figures for every number that lines up or changes.
- Text fields are 16 px on touch screens, or iOS zooms the page when one is focused.
- Model output (prompts, thinking, responses) renders as Markdown (GFM, code, KaTeX math) or raw
  with whitespace preserved, by one Rendered/Raw switch remembered per browser. Headings inside
  model output are at most 15 px; text at most 80ch wide.

## Density

| | Pointer-fine | Touch (iOS) |
| --- | --- | --- |
| Buttons, text fields, pop-up buttons | 32 px | 44 pt |
| Small buttons | 28 px | 44 pt |
| Segmented controls | 32 px track, 28 px segments | 44 pt segments |
| Sidebar rows | 32 px | 44 pt |
| Menu and list items | 32 px | 44 pt |
| Table rows | 44 px | 52 px (as stacked rows) |
| Checkboxes, radios | 16 px, invisible 44 pt hit area on touch | same |

The type scale is `app/src/theme/text.rs`, at the pointer-fine sizes; text fields are 16 px below
768 px (`app/src/ui/field.rs`).

## Shape: one concentric chain

Every radius derives from the window's. `--window-radius` is the window's real corner radius:

| Where | `--window-radius` | Why |
| --- | --- | --- |
| macOS 26 app | 26 px | the window has an empty unified toolbar (`use_toolbar_window` in `app/src/platform/macos.rs`), which gives macOS 26's toolbar-window corners. Measured on macOS 26.6: a title-bar-only window has 16 pt corners; with a unified toolbar, 26 pt. |
| macOS 11 to 15 app | 10 px | those systems' window corners |
| Windows and Linux app | 8 px | Windows 11 corners; the native frame stays |
| Browser | 26 px | no window corners; the design value, so the browser matches the Mac app |

Nested corners are concentric: inner radius = outer radius - the gap between them.

| Element | Radius | Derivation |
| --- | --- | --- |
| Window | `--window-radius` (26) | the system |
| Sidebar panel, side sheets | `--panel-radius` = window - 8 = 18 | floats 8 px inside the window |
| Sidebar rows | 10 | panel 18 - 8 px padding |
| Dialogs and alerts | 26 | free-floating, like a window; 16 px padding |
| Cards and tiles | 16 | page-level surfaces; 10 inside dialogs (26 - 16) and sheets |
| Wells inside cards (thinking trace, code) | 8 | card 16 - 8 px inset; a well with a 16 px inset is square-cornered (4) |
| Menus, pop-up lists, popovers, toasts | 14 | |
| Menu items | 8 | menu 14 - 6 px padding |
| Buttons, text fields, pop-up buttons | 10 | |
| Segmented track | 10; segments 8 | track 10 - 2 px padding |
| Small buttons (28 px) | 8 | |
| Tooltips | 8 | |
| Chips, status pills, the phone tab bar and its items, a tile inside a chip | capsule or circle | a capsule holds a capsule or circle concentrically |
| Checkboxes | 5 | |

When the window radius is under 20 px (macOS 15 and earlier, Windows, Linux) the sidebar is not
a floating panel: it fills the window's left edge with a 1 px `--border` divider, its corners are
the window's, and rows keep 10 px. Nothing in the page touches a window corner on those systems.

The radius scale in `app/theme.json` is: `radius-xs` 5, `radius-sm` 8, `radius-md` 10,
`radius-lg` 14, `radius-xl` 16, `radius-2xl` 18, `radius-3xl` 26; a full radius for capsules. Use
the scale or the panel radius (`panel_radius()` in `app/src/theme/shape.rs`); never a raw radius.

Elevation: no shadows on cards. Shadows only on floating material (`material-float`) and on the
raised segment of a segmented control (one 1 px shadow).

## Layout and spacing

- Spacing scale (Tailwind units): 1, 2, 3, 4, 6, 8, 12, 16 (4 to 64 px).
- Shell from 768 px up: the sidebar panel floats 8 px inside the window (a 240 px column: 8 px
  gutter, 224 px panel, 8 px gutter), `--sidebar` fill, `material-float`, `--panel-radius`
  corners, 8 px padding. At its top: the mark (20 px, ink) and the name, in a 32 px row; then Runs, Prompt sets, Endpoints, Tools, Preferences;
  Settings at the bottom.
- Sidebar rows: 16 px icon, 8 px gap, label, 8 px side padding, 10 px corners, 32 px tall.
  Labels ink at 500; icons muted until their row is selected. The selected row is `--accent`.
- macOS app: the window has an empty unified toolbar, so macOS centers the traffic lights at
  (26, 26) pt: 19 pt from the left edge, inside the sidebar panel's top band. The top 52 px
  (`--titlebar-height`) of the sidebar is kept free for them, and the sidebar's content starts
  below it. That band and the page toolbar's empty areas move the window (`window_drag`; a
  double click zooms).
- Toolbar: 52 px, sticky, in the page column so its contents line up with the content.
  - Top-level screens (Runs, Prompt sets, Endpoints, Tools, Preferences, Settings): the title (the
    page's `h1`, 15 px) then the actions at the end.
  - Detail screens (a run, a prompt set, a preference set, import, new run): a breadcrumb,
    parents in muted ink as links, `/` separators, the current page in ink
    ("Runs / Distill gsm8k"), truncated. The page's `h1` is the display title in the content.
  - Actions: at most one primary (ink) button; the rest secondary; a "…" menu for the rest.
    They sit in the bar from 768 px on a top-level screen and from 1024 px on a detail screen;
    below that, under the title in the content.
- Detail screen header, in the content, from the top: the display title (up to two lines), then a
  row of chips (status pill first, then the objects it uses: model, endpoint, prompt set, each a
  link), then the facts as tiles. 24 px between the title block and the content.
- Facts as tiles: a row of `--muted` tiles, 16 px corners, 16 px padding, each a figure (28 px)
  over its label (12 px muted). At most four, sharing the row equally (two tiles take half each);
  a run with tools adds a fifth, its tool calls, before the time (six columns from 1024 px).
  The first tile may span two columns and hold a progress bar. Never repeat a count shown elsewhere on the screen.
- Phones (below 768 px): a 44 px bar under the status-bar inset holds the back button ("‹ Runs")
  or, on the five top-level screens, the Settings gear. The screen starts with the 28 px large
  title. Once it scrolls under the bar, a 17 px title fades in centered in the bar. The five
  destinations sit in a tab bar: a 56 px capsule floating 12 px from the sides and at least 12 px
  above the bottom, `material-bar` with `material-float`; the current tab is a capsule of `--accent`
  with ink text. `--bottom-chrome` keeps the page end clear of it.
- Page padding: 16 px phone, 24 px tablet, 32 px desktop. Page column capped at 80rem; a run is
  96rem.
- Forms: one column, 40rem wide, grouped in `--muted` cards (System Settings style).

## Components

The components in `app/src/ui`, drawn with the tokens above; `app/COMPONENTS.md` lists them.

- **Buttons** (10 px corners, 32 px, 13 px at 500): `default` ink fill, inverse text, at most one
  per view; `secondary` `--secondary` fill, ink text (toolbar actions, "Load", "Test"); `outline`
  transparent with a 1 px `--input` edge (for a control that must read as one on a busy surface);
  `ghost` no fill until hovered (row actions); `destructive` red ink on red tint.
- **Text fields**: 32 px, 10 px corners, `--background` fill, 1 px `--input` edge (3:1),
  periwinkle focus ring (2 px, 2 px offset, following the corner).
- **Segmented controls** (`ToggleGroup` with `spacing={0}`, the default `TabsList`): a
  `--secondary` track, 2 px padding; the chosen segment in the ground color (white in light,
  near-black in dark) with a 1 px shadow (light) or hairline (dark), ink text at 500; the others
  muted at 400.
- **Tabs** (`TabsList variant="line"`): for switching views of one list, with counts: 13 px
  labels, the current one ink at 500 with a 2 px ink underline on a full-width hairline; the others
  muted. Counts in muted tabular figures after the label.
- **Chips**: 28 px capsules, `--secondary` fill, 13 px ink; a chip that links shows a hover fill
  of `--accent` (on touch it keeps 28 px with an invisible 44 pt hit area). Model names inside
  chips are mono; a plasma tile inside a chip is a 20 px circle. A date is not a chip: it follows
  the chips as plain muted text.
- **Status**: in a header, a status badge: a 28 px capsule in the state's tint, a 6 px dot and the
  word in the state's ink; Completed is a neutral badge with a check instead of the dot, so a
  finished run never reads as a live one. In lists and tables, the dot and the word only. Normal states
  (Completed, Done, Pending) are plain muted words with no dot. Running and In flight green;
  Paused, Pausing and Truncated coral (cut at max tokens or at a run's last round of tool calls);
  Failed red; Thinking periwinkle; Answering green.
- **Tables** (data lists from 1024 px): a header band of `--muted` with 10 px corners and 12 px
  muted labels; 44 px rows divided by straight hairlines; the row under the pointer gets an
  `--accent` layer behind its cells with 10 px corners at its ends; the first column ink at 500; numbers right-aligned and tabular; IDs and models mono.
  Below 1024 px, one stacked row per item with its facts on a second line.
- **Cards** (`Panel`): `--muted`, 16 px corners, no border, no shadow; a header row with a 15 px
  title and its actions, 16 px padding. A card is never inside a card; content inside a card uses
  `--background` wells (8 px corners) or plain rows.
- **Menus and lists**: `material-thick` + `material-float`, 14 px corners, 6 px padding, 32 px
  items with 8 px corners; the highlighted item `--accent` with ink text; a checkmark or icon at
  the end; separators full width; destructive items red ink.
- **Dialogs and alerts**: `material-thick` over the scrim, 26 px corners (the window's), 16 px
  padding, so a card inside has 10 px corners; title 15 px at 600; buttons at the end (stacked full width below 640 px), Cancel secondary. Inside
  dialogs, alerts and sheets `--muted` becomes the ground (light) or the raised tone (dark), so a
  card or group stands out from the material instead of matching it.
- **Side sheets**: `material-thick`; edge to edge on phones; from 640 px they float 8 px inside the
  window with `--panel-radius` corners.
- **Tooltips**: `material-thick`, 8 px corners, 12 px text, shown after a 700 ms hover (keyboard
  focus shows them at once). Info tips (the (i) buttons) are popovers in the same material.
- **Buttons on cards**: a secondary button or pop-up button on a `--muted` card takes the ground
  color in light (the raised tone is too close to the card) and the raised tone in dark
  (`on-card-control` in `app/theme.json`).
- **Action bar** (`app/src/ui/action_bar.rs`): the actions of a long form or a review, in a floating
  panel: `material-bar` + `material-float`, `--panel-radius` corners, sticky 8 px above the
  window's bottom edge, and on phones above the tab bar instead of stacked on it. As wide as the
  form it belongs to.
- **Progress bar**: 6 px capsule, `--secondary` track, periwinkle fill, red segment for failures,
  always labeled in text beside it.
- **Log rows** (sequences in flight, events): mono time or ID in muted, a state word in its signal
  color (mono, lowercase), then the text in Inter. 32 px rows, no dividers.
- **Plasma tile** (`app/src/ui/plasma.rs`): a square of pixel-field cells from a seed (an endpoint's
  or prompt set's id), 8 px corners at 28 px and 5 px at 20 px. Decorative (`aria-hidden`), always
  next to the name it stands for.

## Tool traces

A sample of a run with tools is a trace: a list of requests, each the model's turn (its thinking,
its text, its tool calls) and the results the tools sent back; the last request without calls
holds the answer. The sample viewer shows it in full, a preference card folded
(`app/src/ui/trace.rs`).

- **Order in the sample viewer**: the Prompt card; for each request that called tools, a 12 px
  muted line ("Request 1 of 3 · 2.1 s · 212 tokens"), its thinking (a Thinking card, folded
  unless shorter than 1,500 characters), what the model wrote (an Assistant card of model text),
  and a tool call card per call; then the last request's line, its Thinking trace and the
  Response card; Details last. 8 px between cards.
- **Tool call card**: a card (16 px corners, the sheet's `--muted`, 8 px padding, no border). Its
  32 px header: a chevron, the tool's name in Roboto Mono 13 px at 500, the server in 13 px muted
  ink, an ERROR tag when the result is an error, the call's latency in muted mono at the end, and
  the copy button (the arguments). Open by default; folded when the request made more than four
  calls, so a long trace stays short to scroll.
- **Arguments**: a well (8 px corners, 12 px by 10 px padding) of Roboto Mono 12 px on 19.5 px
  lines. In the sheet the card is the ground in light, so its wells take `--muted` there and the
  ground in dark (`dialog_well`); the input schemas in the Tools sheet use the same well, and the output schema under them when the server gave one (code mode types results with it). Rendered shows the JSON pretty-printed (two spaces, keys in the model's order);
  Raw shows it exactly as the model wrote it. Arguments that are not JSON show as written, with
  "Not valid JSON: shown as the model wrote it." in 12 px coral ink under the well.
- **Result**: a 28 px row ("Result", 13 px at 600; its tags; its copy button), then a ground well
  of mono text as for the arguments; JSON results are pretty-printed in Rendered. An error result
  says "Error result" in the negative ink and its well takes `--negative-tint` with
  `--negative-ink` text. A result cut at the run's limit carries the TRUNCATED tag. A result over
  20 lines or 2,000 characters shows its first 20 lines (2,000 characters, ending "…") and a small
  ghost button "Show all 143 lines".
- **Not run**: a call the sample never ran (it used its last round) says "Not run: the sample
  used its last round of tool calls." in 12 px coral ink in place of the result, and the Response
  card says "No answer: the sample used all its rounds of tool calls." in coral.
- **Data tags**: TRUNCATED (coral) and ERROR (red) are `label-mono` at 11 px in a 20 px capsule of
  the state's tint with its ink, as the review's CHOSEN tag is.
- **Preference card**: one 36 px ground well between the thinking trace and the response:
  a chevron, "3 tool calls · lookup, search" in 13 px muted (each name once, at most three, then
  "+N"), and an ERROR tag (ERRORS for several) when a result is an error. Folded by default; Choose
  and Reject are unchanged. Open, a row per call divided by hairlines: the call as
  `name(arg: value, …)` in 12 px mono (two lines at most), the server and latency in 12 px muted
  at its end; under it the result's first four lines in 12 px mono, muted (negative ink for an
  error). At most 512 px tall; it scrolls inside. A rejected card's calls turn muted.
- **The run**: the chip "5 tools" after the prompt set chip opens a popover (`material-thick`,
  14 px corners, 320 px wide, at most 420 px tall): each server's name at 500 with its transport
  and tool count, then its tools in mono, a renamed one (`docs__search`) followed by its own name
  in muted. The Tool calls tile shows the total and "1.8 per sample" after it. The samples table
  has a Tools column (72 px, numbers right-aligned); phone rows say "3 tool calls" on their first
  line.
- **In flight**: while a sample's tools run its state word is `tool` in ink, and the line under
  the row says "calling lookup… · round 2" in mono ink; a later request that thinks or answers
  says "round 2" there in muted mono.

### Code mode traces

A run in code mode gives the model one tool (`codemode` by default). The model's call to it is
JavaScript, and what matters is that code and the tool calls it made, so the sample viewer shows
that call as a **code card** in place of the tool call card (`app/src/ui/code_trace.rs`). Calls of
any other tool in the same trace keep the tool call card. The Rendered | Raw switch does not apply
to the code: it is always highlighted.

- **Code card**: the tool call card's frame (16 px corners, the sheet's `--muted`, 8 px padding,
  no border; 8 px between its parts). Its 32 px header: a chevron, the tool's name in Roboto Mono
  13 px at 500, "3 tool calls" in 13 px muted ("no tool calls" when the code made none), the
  status tag, the execution's latency in muted mono, and the copy button (the code). Open by
  default; folded when the request made more than four calls.
- **Status tag**: none when the code returned. ERROR (it threw, also from a tool call), SYNTAX
  ERROR, TIMEOUT and MEMORY LIMIT are data tags in the negative tint, as the tool call card's
  ERROR is. The execution's own result says why, in the part "Error the model saw".
- **Code**: the code as the model wrote it (the `code` of the call's arguments, which is what the
  dataset export holds; the execution's normalized code only when the arguments have none), and
  the copy button copies that text. When it differs from what ran (fences stripped, wrapped in an
  async arrow function), a closed row "Ran as normalized code" with the hint "Fences removed and
  wrapped in an async arrow function before running." opens the normalized code in the same well.
  A ground well (8 px corners, 12 px by 10 px padding, `dialog_well`) of JavaScript in
  Roboto Mono 12 px on 19.5 px lines, highlighted by the text view with its own palette. Long
  lines scroll sideways, as any code block does. A program over 20 lines or 2,000 characters shows
  its start with "Show all 38 lines", as results do.
- **Tool calls**: a 28 px line "Tool calls 3" (13 px at 600, the count in muted, "· 1 failed" after
  it when some threw), then one compact 28 px row per call in the order the code made them: a
  chevron, the method as the code wrote it (`lookup.search`, Roboto Mono 12 px at 500), the
  server in 13 px muted ("no such method" in negative ink when the namespace has no such
  method), the ERROR and TRUNCATED tags, and the latency in muted mono at the end. A row opens to
  the call's arguments and its result, in the same wells and with the same Result row, error tint
  and "Show all" as a tool call card's, indented 22 px to the method's name. Rows are closed by
  default: the code says what was asked, and the result the model saw says what came of it.
- **Console**: "Console 3 lines" with a chevron and copy button, then the lines in muted mono in a
  well, as the code printed them (`[warn] ` and `[error] ` prefixes kept). Open when it has at
  most 6 lines and 800 characters, else folded.
- **Result the model saw**: the Result row and well of a tool call card, titled "Result the model
  saw" ("Error the model saw" in the negative ink and tint when the execution failed). For the
  code tool's format it is exactly the tool message: `{"result": ..., "logs": [...]}`
  pretty-printed in Rendered, and the text Cloudflare sends for a failure
  (`Error: Code execution failed: ...`). The TRUNCATED tag says the budget cut it. What the code
  returned before that cut is not shown: the model never saw it.
- **The durable runtime's format**: its tool message is
  `{"status", "executionId", "result", "logs", "error"}`, and the card keeps the same parts.
  "Result the model saw" shows the message's `result` alone: in Rendered pretty-printed, with a
  string that holds line breaks (the declarations `codemode.describe` returns) written on lines
  of its own; in Raw as JSON. A failed execution shows the message's `error` under "Error the
  model saw". When the code returned nothing the well says "(nothing returned)". Under it, a
  closed 28 px row "Tool message as sent" (13 px muted, with the 12 px hint "The exact text the
  model received, with the runtime's status and execution id.") opens the whole message in a
  well, the same in Rendered and Raw, and has the copy button at its end: that text is what a
  dataset holds. When the console output the model saw was shortened, a 12 px muted line under
  the console says so.
- **Lookups**: an execution of the runtime that made no tool call says in the header, in place
  of "no tool calls", which of the runtime's own functions its code calls: "search", "describe",
  "search, describe". It has no "Tool calls" part.
- **Preference card**: the folded line says "2 code runs · 5 tool calls" (13 px muted, with "· 1
  other call" when the model also called another tool), and an ERROR tag (ERRORS for several)
  when a run failed or a tool call threw. Open, a row per run divided by hairlines: a 12 px muted
  line "Run 1 · 3 tool calls" with the status tag and the latency at its end, the code's first 6
  lines in 12 px mono, a line per tool call under it (`lookup.search(query: "rate limits")`, the server and latency at its end, negative ink
  for a call that threw), and the first four lines of what the model saw in 12 px muted mono
  (for the runtime's format, of its result or error, without the status and execution id; a run
  that only looks tools up says "Run 1 · search"). A rejected card's rows turn muted.
- **The run**: the chip names the setup: "Code mode · Code tool · 5 tools" or "Code mode ·
  Durable runtime · 5 tools". Its popover (400 px wide) names the tool in Roboto Mono at 500 with
  the setup after it in 12 px muted, and under them a small segmented control over three views.
  Methods (Connectors for the runtime) lists each namespace (Roboto Mono at 500 with "2 methods")
  and its methods as the code calls them (`lookup.search`), each followed in muted by the tool's
  own name when it differs (`list_issues`, from `list-issues`) and, when the namespace holds
  tools of several servers (all under `codemode`), by the server; a connector of the runtime
  also shows its hint and the first four lines of its server's instructions, each under its name
  in 12 px muted. Types shows the generated TypeScript declarations in a mono well with a copy
  button and the release they follow: for the code tool the ones the model was given, for the
  runtime a well per connector, as `codemode.describe` returns them. Description shows the
  tool's description as the model was given it, in a mono well with a copy button. The tiles
  show "Code runs" (executions) and "Tool calls" (the calls the code made), each with "1.3 per
  sample"; the samples table's Tools column counts the calls the code made.
- **In flight**: the state word is `code` in ink and the line under the row says "running code ·
  lookup.search…" (the calls in progress, two names and "+N" after them), then the calls made so
  far ("3 calls") and the round, in mono: "running code · lookup.search… · 3 calls · round 2".
- **Export**: a run's export says, above its options, that each record includes the code tool, the
  code the model wrote and its results as the model saw them, and that the tool calls the code made
  are not records of their own (Raw keeps them with the trace). For the runtime's format it also
  says that the executions that search for tools and describe them are in each record, and that
  results carry the runtime's status and execution id.

#### Choosing code mode (New run)

"Use tools" shows a row "Mode" with Direct tools | Code mode and one line under it: for code mode
"The model writes JavaScript that calls the tools, and only the result goes back." Picking servers
and tools is the same in both.

In code mode the same row continues under a hairline with "Setup": which of Cloudflare's setups
the run reproduces. An (i) after the word says that a model trained on one setup does not know
the other. Under it, a radio row per setup: the 16 px circle, the name at 500 ("Code tool",
"Durable runtime") and one 12 px muted line that starts with Cloudflare's function in mono
(`createCodeTool`, `createCodemodeRuntime`) and says what the model does there. The whole row
takes the press. A setup added later is one more row.

The Tool settings group adds, under a "Code mode" heading in the group, the tool's name (mono
field), the code timeout, the result limit in tokens and optionally in characters, the memory
limit and the tool's description. The result limit in tokens is empty by default; its placeholder
is the setup's own limit ("6000" for the code tool, "No limit" for the runtime), and an empty
field is sent as null (0 does not cut).

- **Code tool**: the namespaces (One per server | All in codemode, with an example under it). The
  description is Cloudflare's template until "Customize…" is pressed: the text area then starts
  as that text, where `{{types}}` stands for the declarations.
- **Durable runtime**: in place of the namespaces, "Connector hints" (a line per picked server:
  its name in mono and a field) and a "Server instructions" switch. "Customize…" reads the
  description the runtime writes for the picked servers and their hints from the server (the
  button says "Reading…" meanwhile; the app keeps no copy of Cloudflare's text), and the text
  area starts as that text. What is sent then replaces the whole description.

Each setup keeps its own description text. "Reset to default" goes back to sending null, and a
description that is empty or still the default's text is sent as null. Each field shows the
server's message under it when it is rejected; the group opens to show it. Run again copies the
mode, the setup and every code setting.

## Data visualization

- Lines 1.5 px; the main series periwinkle, comparison series gray, seqs as a gray step line.
  Fill under the main line a flat 14% tint of its color.
- Axis labels `label-mono` in muted ink; gridlines dashed hairlines; a threshold is a dashed line
  in the series' color with a mono label.
- The readout (hover) is `material-thick`, 8 px corners, mono values.
- A flag on a chart (an annotation) is a capsule in the signal's tint with `label-mono` text. On a
  run, once there are readings on both sides of the last seqs change, a periwinkle flag gives the
  change in tokens per second ("+102% TOK/S").
- A live run's time axis counts back from NOW ("-10M ... NOW"). Paused time is cut out of the axis
  and marked with a dashed line; across days, a session's first label carries the date.
- A run's samples bar (tabs and search) becomes `material-bar` when it sticks under the toolbar and
  shows the run's progress in it.

## Iconography

Lucide (`app/assets/icons`, added with `app/tools/lucide-svg.mjs`), 16 px, 1.75 px stroke, muted,
in navigation and as single affordances only.

## Motion

- Easing `--ease-out: cubic-bezier(0.23, 1, 0.32, 1)`. Press 140 ms, hover 180 ms, UI 220 ms,
  overlays 300 ms.
- No decorative motion. Progress bars and charts update in place.
- The toolbar's material and a phone's small title fade in over 200 ms (opacity only).
- Reduced motion: transitions on transform are removed; opacity and color remain.

## Touch and platform (Apple HIG)

- On touch screens every control is at least 44 x 44 pt; checkboxes, radios and switches keep
  their size and grow an invisible hit area.
- Safe-area insets on the phone bar, tab bar and sticky action bars (`viewport-fit=cover`).
- Keyboard: Tab reaches the skip link, the sidebar, the toolbar and then the content; every
  control shows the periwinkle focus ring, following its shape.
- Increase Contrast darkens secondary text, dividers and control edges and makes materials
  opaque; Reduce Transparency makes materials opaque; Reduce Motion removes travel; the theme
  follows the system unless set in Settings.

## Platform differences

The app draws every platform with the same components (nsh 0.6.1). Where a platform cannot draw
a rule above, the app does this instead (`app/COMPONENTS.md`, "What nsh does not do"):

| Rule | Where it differs | What the app does |
| --- | --- | --- |
| Materials blur what is behind them | Linux (GTK 4 has no backdrop blur) | The opaque fallback fill, as with Reduce Transparency |
| The toolbar, section bars and action bars are sticky | Every platform (nsh has no `position: sticky`) | The toolbar and the action bar float over the page's scroll view; table headers scroll with their rows; the export preview moves down by the scroll offset |
| The sidebar floats 8 px inside the window | Linux: the window's radius is 0 (GTK draws the frame); Windows: 8 | Below 20 px the sidebar fills the window's left edge with a hairline (Shape) |
| Toasts stack in a deck | Every platform (no stacked deck in nsh) | Toasts are a list at the bottom right, three at most, 4 s each |
| The phone layout below 768 px | Linux (the window's minimum width is 900 px) | Checked in the browser build at 390 px |

## Voice

- Plain, exact, short. Buttons say verb and object ("Start run", "Import prompts").
- Every string earns its place: no subtitles that restate a heading, no hints that repeat a
  placeholder or a default, each count shown once.
- Banned: seamless, unlock, supercharge, effortless, magic.

## Do and don't

Do: print zeros as zeros, missing values as a gray dash; show the true ratio on progress; keep an
empty section's frame and say what will appear; make nested corners concentric.

Don't: borders on cards, a card in a card, icons on every card header, sparklines on numbers,
pulsing live dots, a hero on any screen, a colored sidebar, a periwinkle selection, clear or
refracting glass, material on cards or rows inside a page, the pixel field behind text, uppercase
outside `label-mono`.
