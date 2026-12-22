# lernie — Style

What the desktop seat LOOKS like, and where that is decided (bl-73d2; operator
verdict 2026-09-06 on the window as it stood: *borderline unusable, so ugly
and unintuitive*). The language's home is the phone seat's
`docs/STYLE.md` in yog-android — its three rules, its palette, its six-state
ruling and its anatomy are adopted here verbatim and are not restated where
they hold unchanged. This file states **the desktop's information
architecture** and **the desktop's deltas**, each with its reason. It is
normative: a pane that departs from it is a defect, and the fix is here or in
`src/ui/theme.rs`, never on the pane.

`docs/DESIGN.md` says what each pane IS and why it exists; this file says what
it looks like and where a person's eye goes first.

## 1. The three rules, and what they cost this window

1. **Colour means state** — six states, six accents, no seventh (operator
   ruling 2026-09-06): green asks for you, blue is working, purple is the
   model generating, orange is a note that wants salience, grey is done,
   red is an error that will not mend itself. Hierarchy comes from spacing,
   size and alignment. So the selection highlight is a brand tint, not a
   colour of its own; a heading is a size, not a hue; and the one row a
   person needs is the one wearing green.
2. **No outlines, except on what floats** (amended by DESIGN §4.42). No
   control is bordered and no pane is boxed; an overlay, the completion
   menu and the panel at the head of a transcript wear a one-point
   frame in `HAIRLINE`, because a stroke on a thing that floats says what is
   over what. The sentence that follows is the rule as it stood. The three
   columns meet at a `HAIRLINE`; a row is bare ground and tints under the
   pointer; a control is a `SURFACE` tint with no stroke; the one stroke on
   the glass is the brand ring on **whatever holds the keyboard** — the field
   with the caret, the control a Tab landed on, the row it landed on.
   **Delta:** the phone rings only the caret's field, because a thumb never
   tabs; a desktop is driven from the keyboard, and a focus that cannot be
   seen is a focus nobody can use (DESIGN §4.11). The window
   it replaces was a grid of grey chips — every act a bordered button, every
   pane a framed box — and a grid of chips is a face with no hierarchy.
   **Relaxed 2026-12-06 (bl-7d9f; operator ruling).** The rule above was inferred
   from a wish for a modern look and was read more strongly than it was
   meant. **A control may be bordered**: a button, a field or a chip may wear
   a `HAIRLINE` wherever that is what makes it read as a thing to press. What
   stays refused is what the rule was written against — the grid of grey
   chips and the pane boxed for its own sake. A bare
   control is still permitted; neither form is a defect.
   **Every button and every text field wears the hairline** (bl-751f): a
   pane floats on `SURFACE`, which is a control's own fill, so on a pane a
   bare button was a word among words and a bare field was its hint alone.
   A row, a link and a tab stay bare.
3. **One module.** `src/ui/theme.rs` holds every byte, size and gap;
   `src/ui/theme/visuals.rs` is the one adapter into egui, installing the
   tokens as a `Style` at the top of every frame; `rules/no-literal-colour.yml`
   refuses a colour spelled anywhere else. A pane asks for a colour by the
   name of a state and for a gap by the name of a step.

## 2. Information architecture: what a person sees first

**The window is one column beside a bar** (DESIGN §4.42, bl-7859; §4.44,
bl-f772; it was two columns until the operator's ruling of 2026-10-12, and
three before that). The **bar** on the left lists the aimed workspace's
chats (DESIGN §4.48 item 9): collapsed, a column a few characters wide — the
preferences' gear, `+`, and for each chat the `!` where it wants a person and
as much of its name as the dragged width holds — until the pointer is over
it, then top to bottom the gear and the pin, `+ new` with its chord, the
filter, and the chats, each one line in fixed columns: the triangle that
shows its sub-agents, the agent's name, `!`, the ball count, the
running-agent count, the short title. It stays open 0.75 s after the pointer
leaves, or always while pinned (the pin persisted); its edge
drags either width, and both are remembered (DESIGN §4.45). The **workspace** is the status bar's first run,
the one place on the glass a workspace is chosen (bl-0baf). Over the transcript stands the
column's **head**: the seat's mark at its right end, a door to the settings
pane, and left of it the **tab strip**, one tab per conversation opened in
that workspace, the selected one over a brand hairline, a faint `×` closing
each. The baseline is the
Hermes Agent terminal UI, aped part for part, with one order reversed
(DESIGN §4.45, bl-4792): the transcript fills the window, the **prompt
line** stands directly under it, and the one-line **status bar** stands at
the window's bottom edge across its whole width (DESIGN §4.48), so the words
typed are beside the words they answer. Nothing else is on the glass until it is asked for, and it is asked
for by a slash verb or a key — and comes as a framed box floating over the
transcript, above the prompt. A width buys wrapping and nothing else; there is
no shape and no yield; the one dragged edge is the bar's. **Every control tells** (DESIGN §4.46): rest the pointer on one for half a second and a sentence says what it does, and the chord that fires it where one is bound; the settings pane (`/settings`, Ctrl+,) tunes that delay with the rest of the seat's own knobs.

**The eye lands on green.** The ask above the prompt is a green-framed box;
a dropup's check is green for the moment its list is fresh; the switcher's
asking rows wear `?` in green, and a chat that wants a person wears `!` in
green on the bar. The prompt line does not change while a
conversation asks (bl-81d0). A window with nothing waiting has nothing green on it.

**The status bar is the workspace's, the chat's and the seat's** (DESIGN
§4.42 item 11 and §4.48 item 4, as bl-0baf amends them). One line across
the window, left to right: `workspace ⏶` `┃` `machine ⏶ | provider ⏶ | model ⏶
| effort ⏶ | options ⏶` … `state · elapsed | tokens in · out | cost |
context N% | name` `N !` `version`.

- **The workspace** is the one place a workspace is chosen. Its dropup lists
  every workspace, `+ new workspace` (the founding flow) and `manage
  servers`, and **beside each workspace a gear** that aims the window at it
  and opens the settings on its Workspace pages.
- **The divider** stands exactly on the left pane's right edge and moves
  with it in the same frame as the pane slides or is dragged, pushing the
  chat's controls over. Left of it is what the whole pane is about; right of
  it is the one chat. The workspace's name is cut with `…` to the pane's
  width — a collapsed bar included — so the divider keeps the edge.
- **The chat's five** — machine, provider, model, effort, options — are each
  a dropup **whose label is its value** (`server`, `housevendor`,
  `house-model-1`, `effort medium`, `fast`), or its name in weak ink where
  nothing has said (`options` with none on). **They are per chat, never per
  workspace**, and a pick sets the one chat: the four values in force with
  the picked one replaced. **Whose they are is in the ink**: the workspace's
  default stands in weak ink on the line, a chat's own in body ink; and
  under each list one weak sentence says it — `this chat's own`, or `the
  workspace's default — a pick sets this chat only` — over `workspace
  roles…`, the door to where the defaults are set. A chat with its own has
  one row more, last: `use the workspace's setting`. Picking a provider
  sets it with a model it offers (the one in force where it offers that,
  else its first); picking a machine lists the providers on it. With no
  chat selected the five say what the next chat will start on, and a pick
  is kept for it. With no workspace aimed the line says `no chat selected`.
  Against a server too old to set one chat's own, the lists stand down in
  weak ink and the sentence says so; a pick there writes nothing.
- **The facts** stand at the right end in weak ink, the state first in its
  state's ink — where the notice stands while there is one, and Esc puts it
  down — then the chat's name, the switcher's door; then the seat's: the
  dial sentence in red while the aimed server will not dial, `N !` in
  green while any chat on any server asks (a click goes to the first of
  them: the next marked chat of this workspace, else the next workspace
  holding one; bl-23b2), and the version. A notice or
  a dial sentence longer than the line stands whole, wrapped, just above it.

A selector's mark is `⏶` in faint ink inside its door; while its list is
open it is `↻` in the annotation accent (the palette has no yellow) and then
`✔` in the attention accent once the answer has landed. A door that holds
the keyboard wears the brand ring, and Enter or Space opens it. **What runs
out of width degrades and nothing overflows**: the facts drop from the
right; then the controls' labels shorten (`effort medium` → `medium`, each
cut with `…` to a fixed width); then the trailing controls fold into one
`more ⏶`, whose list says every one of the five whole and opens the one
picked. What a chat runs on is said in one place: the box carries no pill.

**A conversation's facts are a card, then a rule.** At the head of its
transcript, the conversation panel: a framed card with its name, server and
workspace, model, spend and where it hangs, one line each, the long ones behind
`▸` folds. With nothing selected the column is empty but for the seat's
mark, large and centred, and one line under it in `INK_WEAK` naming the ways
in (`/help for commands · Ctrl+X for a conversation · Ctrl+N to begin`).
Under the transcript, the prompt; under everything, the status bar.

**A transcript is read by its gutter.** `❯` is the operator, `┊` the model,
a tree of stems the working — `+ 2 tool calls · 1 thought` at rest, open
`├─ ✓ Bash("…")` over one elided line of its output, `└─ ✗` in the error
accent, a step in flight whole — and `───` parts the turns. No block wears a side rule and
every block stands on a faint bubble that says its role (§5), and a
message this seat sent stands at the end in `INK_WEAK` until the server's
row replaces it.

## 3. Ground, elevation, ink, accents — the phone's structure, re-pitched

*Amended by DESIGN §4.48 item 3 (bl-7942): the structure below stands and
the neutrals are re-pitched softer against the Hermes Desktop baseline — a
cool near-black ground, closer rungs, a more visible hairline, lighter weak
ink, every tint at a lower alpha; the states' hues and the brand are kept.*

The palette's structure and its six accents are the phone's, byte for byte
(`src/ui/theme.rs`): `GROUND`, `SURFACE`, `RAISED`, `HAIRLINE`; `INK`,
`INK_WEAK`, `INK_FAINT`; the six accents under `State`, with `Rest` wearing
`INK_WEAK` on purpose and the brand being the working blue. **The neutrals
are this seat's own** (bl-4f67), set by eye against the baseline's default
theme on the probe display: the ladder is `13,16,21` → `20,24,31` →
`28,33,42` with a `44,52,66` hairline — the ground is the baseline's column
ground to the byte, each rung lifts rather than jumps, and the hairline is a
step more visible because it draws bubbles; the inks are `230,232,236` /
`160,166,176` / `96,102,112`, cooled to the ground's hue and the weak one a
step lighter; and `TINT_ALPHA` is `0.12` where it was `0.16`, read off the
baseline's chosen row, so the operator's bubble (half a tint), the hover
wash (three quarters) and the chosen row (one tint) all soften together. The four properties the phone asserts are
asserted here too (`theme::tests`): the ladder climbs, ink reads on every
rung at 7:1 / 4.5:1, no accent is louder than two-thirds saturated, and an
unknown wire word is unstyled rather than restyled.

**The wire's states read onto the six** (`theme::state_of`, `theme::tone_ink`,
REMOTE §11): a held driver is `Inference`, streaming is `Working`, stopped is
`Error`, settled is `Rest`; the row tones `good`/`bad`/`live`/`in-flight`
read the same way the phone reads them, and `plain`/`weak` are the ink
scale. **A speaker is told by weight** (`theme::speaker`): the operator's rule
is the brand, the model's is full ink, a peer's is weak, an ended sender's is
faint.

The QR symbol keeps black on white (`QR_PAPER`, `QR_INK`) whatever the
window is, because a camera reads it and no theme may tune it.

## 4. Scales: the desktop's deltas

Spacing is the phone's, `XS 4 · S 8 · M 12 · L 16 · XL 24`, plus one step
under it, `XXS 2` (`theme::space`). **Delta:** the default item gap is `S`
across and `XXS` down, and a control is padded `S` across and `XXS` down.
Columns of single-line rows at the phone's gap is a window one third
empty; a desktop reads a stack of short lines as prose rather than as a list
of targets; and a covering pane must fit the narrowest shape the layout
promises (DESIGN §4.32's density constraint), which the phone's smallest
step overruns.

Type is four sizes and no fifth (`theme::type_scale`): `SMALL 11 · MONO 12 ·
BODY 14 · HEADING 18`. **Delta:** the body sits one point under the phone's
and the heading two, because a desktop is read at arm's length and holds
its columns of prose side by side where the phone holds one; 13 was the first pass and
read as spartan at 1440×900 (bl-f251), and 14 is the point the density
constraint still admits. **Prose has a leading**, `LEADING 21` — one and a
half bodies — laid only under a transcript body (`theme::paint::prose`); a
row, a control and a label keep the font's own height, so that a paragraph
and a list are told apart by the air between their lines.

**Delta:** a list row stands `ROW 24` points tall where the phone's touch
target is 48 — a pointer's target is not a thumb's, and a list of
conversations at 48 a row scrolls twice as much; a control is its word plus
its padding, no taller than it needs. **A row with lines beneath its head
stands as tall as its lines** (`theme::paint::Row`; bl-2997): the head at
the body's own height, each line beneath at its own, `XXS` of air above and
below and none between — a head over one small line is `XXS + BODY's
height + SMALL's height + XXS`, about a sixth under the `ROW + SMALL's
height + XXS` of a head centred in `ROW` with a line hung beneath, which
spent a third of the block on air. A block's corner is `RADIUS 6` in
proportion; a state's rule is `RULE 3`, as on the phone.

## 5. Anatomy

**A column heading**: `HEADING` size, `INK_WEAK` at rest, `INK` with the
brand `›` mark when the arrows are its. No fill, no rule under it.

**A row** (`theme::paint::row`): full width, `ROW` tall, its words at the
left edge plus `M`, elided at the width it has. Bare ground at rest,
the hover wash (`theme::hover`, the brand at three quarters of the selection
tint) under the pointer, `RAISED` tint plus a brand rule when it is the
aimed or selected one; a state rule at its left edge when it has a state to
show. A row with lines beneath its head (`theme::paint::Row`) is one block:
the tint, the rule and the ring span every line of it. Its words carry more than one ink on one line — name in `INK`, count
in `INK_WEAK`, the asking count in the attention accent — and that order is
the hierarchy. Never a `Button` and never a `selectable_label`: both draw a
box.

**The column's head** (`tabs::render`): one row, `ROW` tall, at the top of
the column. The seat's mark (`theme::paint::mark`; bl-036a) at the right
end, `ROW` square — the mark's own two hues on the bare ground, the hover
wash under the pointer and the brand ring while it holds the keyboard, as any
door — and the tab strip wrapping in the room left of it, each run whole.
With no tab open the mark stands alone.

**The bar's head** (`bar::head`): links at `HEADING` with `S` of air
inside each seat (`theme::paint::heading_link`; bl-bc9d) — the gear `⚙` in
`INK_WEAK` at the left, always, the preferences' door; and right of it, only
while the bar is open, the pin with its word. The one place a link is larger
than its word, because a target a pointer reaches for at the top of a column
is reached for often. `+ new` is the row under it.

**A bar row** (`bar::rows`, `theme::paint::Chat`): one line, `ROW` tall, in
**fixed columns** that stand at one x on every row of the list, each slot
keeping its width when it has nothing to say:
`⏵` · name · `!` · `⏺N` · `▶N` · title.
The triangle, `⏵` shut and `⏷` shown, at `SMALL` in `INK_WEAK` (`INK` under
the pointer) under a seat of its own, on a chat that has sub-agents; the
agent's name in `INK` at `BODY` (the selected one's in the brand), cut with
`…` at its column, which is as wide as the widest name listed and at most
45% of the row; `!` in the attention accent — **the one mark** for asking,
flagged, unread and failed alike; the balls under it as `⏺N` in `INK_WEAK`
and the agents running under it as `▶N` in the working accent, each blank
at zero — **two counts are never two bare numbers**, so each wears its own
glyph and its own ink; then the short title in `INK_WEAK`, cut at the width
left. A sub-agent's row is the same row, its triangle and name stood in a
step a level INSIDE the name's column, so the columns after it do not move.
The state rule stands at the left edge as on any row. While the pointer is
over it — `🗑` in `INK_FAINT` at the right end under a seat of its own
(bl-e837), lit with the wash like every door; the row keeps its wash while
the pointer is on the trashcan or the triangle. Collapsed, the `!` slot and
the name alone. Over the rows, a `PINNED` heading in the brand at `SMALL`
only while a chat is kept, and the age separators. **The deletion's confirmation**
(`bar::confirm`): the overlay's box in the error accent, on the prompt — its name
on the first line with *Enter deletes · Esc keeps* at the line's other end in
`INK_WEAK` at `SMALL`, the conversation's name in `INK`, then `keep` in
`INK_WEAK` and `delete` in the error accent, two tab doors, the way out first.

**A threaded row** (the conversation list): the row above at its depth, with
the connector rails in `INK_FAINT` — the phone's L-shaped threading idiom —
its first line in the row's tone and every line after it in `INK_WEAK`.

**The status bar** (`status`): one line of `SMALL` runs. First the
workspace's selector; then **the divider**, the panel's own hairline from
the line's top to the window's bottom at the left pane's right edge
(`bar::stands`, read once a frame by `shell` for both); then the chat's five
selectors parted by `|` in `INK_FAINT`, each in `INK` saying its value (its
name in `INK_WEAK` where it has none) with its mark inside the same door —
`⏶` in `INK_FAINT` at rest, `↻` in the annotation accent while its list
reloads, `✔` in the attention accent once it has. With no chat selected the
five are one run, `no chat selected`, in `INK_WEAK`. At the right end, laid
from the edge: the version in `INK_WEAK`, the count in the attention accent,
the dial sentence in the error accent, then the chat's name in `INK` and its
diagnostics — the state word in its state's ink, every other in `INK_WEAK`.
The line degrades in this order (`status::fit::plan`): facts drop from the
right; labels take their short spelling cut to `CAP` (64); trailing controls
fold into `more`. **Every control keeps its slot in the laying order whether
or not it stands**, and a sentence standing above the line is laid after
it, so no door changes its id — and loses the pointer or the keyboard —
when the pane's edge moves. **The selectors and the name are links**
(`theme::paint::link`): the same run at the same width, bare at rest,
the hover wash under the pointer with the pointing hand — never a box, never a
button, because a fact you can open is still a fact.

**The dock** (`dock`): one `SMALL` line in the working accent, a link
(`theme::paint::link`) — bare at rest, the hover wash under the pointer —
that unfolds it into a row apiece in the row idiom. Every seat that senses
a click is one of these three — a row, a link or a tab, or egui's own
button — and lights (DESIGN §4.45 item 6).

**A dropup** (`status::dropup`): the overlay's frame (`SURFACE`, the hairline,
`RADIUS`) over a span of the window rather than across it, its left edge at
its selector's — or at `more`'s, for one it folds — its foot on the status
bar's top edge; the keys in `INK_WEAK` at `SMALL` on the
first line, then one row per choice in the row idiom, the row in force led by
`•`, the cursor's row selected. **A workspace's row ends in a gear** (`⚙`,
a tab in `INK_WEAK`, a seat of its own so its click is never the row's).
**A list that stands down** (the chat's five, until the server takes a
chat's own setting) lays its rows in `INK_WEAK`, then one sentence in
`INK_WEAK` at `SMALL`, wrapped, then the `workspace roles…` link in `INK`.

**The prompt line** (`composer`): `›` in the brand at the left edge plus `M`,
the draft in `INK` beside it at `BODY`, continuation lines indented to the
draft's edge, the hint in `INK_WEAK`; `SURFACE` under it inside a
`HAIRLINE` at `RADIUS` with `S` of air, the brand ring while it holds the
caret, and no asking cue: it looks and hints the same whether or not the
conversation asks (bl-81d0). At its trailing end, beside the field at every
width, the send door, a `ROW` disc in the brand (`INK_FAINT`
while the box is empty) with `›` in `GROUND` on it. It is as tall as its
lines and never taller.

**An overlay** (`overlay`): a `SURFACE` box with a `HAIRLINE` frame and
`RADIUS` corners over the transcript, `S` under the top of the pane and `L`
in from each side, padded `S`. **Its head** (bl-751f): its name on the first
line in `INK` at `HEADING` — **the name is the word that opens it**, so
`/find` and the pane's title are one word —
with what it is open on beside it in `INK_WEAK` and the way out at the
line's other end — *ESC* in `INK_WEAK` at `SMALL` inside a `HAIRLINE` seat,
and a click on it is the key (bl-a4bd); under the name, the menu's own
sentence for that word in `INK_WEAK` (`slash::summary`, one text for the
menu, the help pane and the pane); then a `HAIRLINE`; its body under that. The
completion menu is the same box as tall as the rows it lays — a window of
them around the chosen one, never a scroll — with the keys said in one
`SMALL` line above them; a row is the row above — `/word` in `INK`, its
sentence in `INK_WEAK` from a fixed column (`slash::COLUMN`), and on the
first row of each subject (*this conversation*, *this workspace*,
*everywhere*) the subject at the right end in `INK_FAINT` at `SMALL` where
the row has the room (bl-751f) — and the chosen one wears `RAISED`. The
help pane lays the same words and the keys in the same two columns.

**The item — the one shape a pane's body is laid in** (bl-fba7;
`theme::paint::item`, `laid`). What a thing is called in `INK`; what it is, a
line per fact, in `INK_WEAK` under that; whatever acts on it at the right
end, laid right to left; a hairline beneath. Under `STACK` (400) the controls
stand under the words, same order, same edge. It is the settings page's row,
and every listing and every form in a covering pane or a settings page is
made of it: balls, agents, history, prices, roles,
machines, connections, invites and doctor. A **section** is `L` of air, its
word in `INK_WEAK`, and the hairline its first item stands on. Three
consequences: a box has a label beside it and never only a placeholder; a
reason a control stands down is that row's own sentence in weak ink, never a
warning under the buttons; and a section names its server only where the
seat reaches more than one (`Model::place` says the same of a pane's
workspace line).

**The ask is removed** (DESIGN §4.42 item 8; bl-8b6a). Operator ruling
2026-12-04, verbatim: *"Remove this ENTIRELY. I don't want the multiselect
shit. Models can just ask me questions."* Nothing stands between the
transcript and the prompt line; no call parks for an approval (bl-72a4; PROTOCOL
20), so a model that needs a decision asks in prose. The field's attention
tint and its hint *it is asking — …* went after it (bl-81d0): what says a
conversation waits is the `!` on its row, the status bar's `N !` and the
transcript's own rows.

**A working** (`chat::working`): stems `├─` `└─` `│` in `INK_FAINT`; its
one line `+ 2 tool calls · 1 thought · 1 intermediate response` in
`INK_WEAK` — its counts by kind, a kind with none left out — a full-width
row that lights across the bubble and opens every step it hid — and only
where the turn's final prose stands: a working with no answer after it
stands open on its compact steps (bl-8b6a); a finished
call compact as a row, `✓ name("preview")` with the mark in `INK_WEAK` or
the error accent and one line of its output elided beneath; a finished note
`· who · first line…`; a step whole `● name("preview") ✓` with the dot in
the brand, its card carrying the call's whole input in the monospace
family — the first string value in `INK` as written, real newlines, then
every other key beneath it, one `key: value` line each in `INK_WEAK`, the
value as compact JSON (bl-81d0), nothing elided, wrapped at the width —
above the output, a result folded to its head and unfolded in place
(bl-8b6a). **While the last turn runs with no row of it in flight**, and
**after a sent message while the roster says a driver runs the
conversation** (bl-81d0), one live line at the transcript's foot,
`¦ «live» waiting on the model` (or *the model is responding — nothing said
yet*, *the model is thinking — no words of it have arrived*, as the stream
says), the glyph in `INK_WEAK` and the words in the model's weight (DESIGN
§4.45 item 5).

**A conversation header** (`chat::subject`, retired by §4.42; the rule carries it): the name at `HEADING` in
`INK`, the state word beside it in its accent, the model-and-spend line in
`INK_WEAK`, the subtree path in `INK_WEAK`, a provider's refusal in the
error accent above the spend, and `S` of air before the transcript.

**A block** (the transcript, `chat`): aligned, guttered, and bubbled by
role (DESIGN §4.45 item 7): a fill at `RADIUS` behind the whole block, the
operator's on the brand's tint, a trail on `GROUND` inside a `HAIRLINE`,
intermediate prose on `SURFACE`, the turn's final prose on `RAISED` — the
model's three rising toward what is read, the operator's the one hued fill,
all faint (`theme::bubble`). Every block starts at the same left edge with its glyph in the gutter —
the prompt's `›` in the brand for the operator, `¦` in `INK_WEAK` for the
model, `·` in `INK_WEAK` for a peer, a tool's answer or the machinery —
then who spoke in their weight (`theme::speaker`, the error accent on a
failure) and the body as prose, laid at `LEADING` and wrapped at the width
it has — save a fenced code block, which is laid in the monospace face on
`SURFACE` at `RADIUS`, fences unpainted, never wrapped and scrolled sideways
inside the column instead (`chat::code`, bl-beef). A turn's working (its calls, results, reasoning and the prose between) is
one block on the trail's bubble that folds in three stages (DESIGN §4.45
item 5): a step in flight whole, a finished step compact to a line or two
elided at the width, a settled turn's working one counted line; a toggle
remembered. Open, each step stands each step on a painted stem
(the roster's own rails and elbows) with `●` in the brand for a call, `✓`
in `INK_WEAK` or `✗` in the error accent for a result, folded to its head
with the unfold control carrying the size of what is hidden. A `response`
line on an elbow parts a trail from the prose after it; a `HAIRLINE` parts
one turn from the next; `S` of air parts everything else.

**The panel at the head** (`chat::panel`): a `SURFACE` card with a
`HAIRLINE` frame and `RADIUS` corners, `M` across and `S` down inside, one
fact a line — the name in `INK`, the rest in `INK_WEAK` — and the seat's
card the same with each server's line in the attention accent while any of
its workspaces asks.

**The composer** (`theme::paint::composer`): a `SURFACE` field
`COMPOSER_ROWS` lines tall, a `HAIRLINE` at rest, the brand ring when focused,
no tint for an asking conversation; `send` inside it at the
bottom right, in the brand on the brand's tint. Its height is allocated from
the rows and grows only from the words, never from the panel it stands in.
**A control**: `SURFACE` fill inside a `HAIRLINE` (§1 rule 2), `RADIUS` corners, its word in
`INK`; `RAISED` pressed or open; `INK_FAINT` disabled and still on the
glass; the attention accent on an armed irreversible act. **A compact
control** is a glyph and a word in one run — `theme::worded` — and the glyph
is a token of the theme, asserted to have a glyph in the body font. **Every control carries its help** (DESIGN §4.46 item 2): one sentence in the operator's terms, shown as a tooltip — the overlay's `SURFACE` box, its `HAIRLINE` frame, `BODY` in `INK` — after the pointer has rested `help_delay` on it, ending ` · <chord>` where a key fires the same act. **A slider** (`theme::paint::slider`, the settings pane): `RAISED` as its trough with the selection's tint up to the handle, the handle a `RAISED` disc ringed in the brand, its number after it, arrows moving it while it holds the keyboard, and the brand ring around the whole run while it does. **A toggle** (`theme::paint::toggle`): a check box in the control's fill, the brand check.

**A strip** (the window's acts, the aimed workspace's acts): compact controls in
one wrapped row, a short verb each — `refresh`, `verbs…`, `roles…`,
`unmake…` — never a sentence, so that at the roster's own width the six
stand on two lines and the eight on three. A verb that opens a pane carries
the ellipsis; the one that only asks does not.

**An empty state** (`theme::paint::empty`): one sentence in `INK_WEAK`,
wrapped, that names the next act — *no conversations here yet — begin one
with + new below*, *nothing is waiting on you — a conversation that asks
will appear here* — never only what is missing. Weak because it is the absence of
content said once; a wait (*waiting to hear…*) is the same shape, because it
resolves itself and the reader needs to know only that.

**A notice**: one sentence in the state's ink — `Error` for a refusal or an
unreadable answer, `Annotation` for a note — with no fill and no box, in the
rule's state slot, or whole and wrapped just above the rule where the slot
cannot hold it beside every fact (§2); Esc dismisses it.

**The words on the glass say what the thing is** (bl-a423; DESIGN §4.48
item 10). No label, help sentence, heading, empty state or menu summary says
*fleet*, *board*, *trail*, *drone*, *watcher*, *standing*, *disband* or
*arm*: the glass says **agents**, **balls**, **command history** and
**checker** (the cheap model that reads what the agents do), and a
destructive act is *confirmed*, not armed. The wire's op names and the
code's identifiers keep theirs; text a server sends is painted verbatim and
is the server's to fix. **A settings page has no head of its own**: the
breadcrumb is its head, a Workspace page's first line is the workspace it is
about (`Model::place`) in `INK_WEAK`, and it takes the page's width — the
command history included, which is a narrow pane only where the advanced
mode docks it.

**The conversation's pane** (DESIGN §4.53): at the window's right where
there is room for it, floating where there is not. Its head is one line —
the tabs `files` and `activity` as weak words, the standing one in `INK`
over the brand's underline, and a `−` at the trailing end that folds it —
over a `HAIRLINE`. Its handle is the word `context` under `+` or `−` in the
column's head, in weak ink like the mode's word beside it. Everything under
the head is sections of items: a directory is an item whose title is its
path and whose lines are its files, each a door in `INK` with its size in
`INK_FAINT`, set in one `S` under the title. A file's text replaces the
list: `back to the list` in weak ink, the file's name in `INK`, then either
`save` and `revert` (bordered, live only while the text differs) or one
weak sentence saying why there is neither; the text below is monospace on
the pane's ground, wrapped, the only part that scrolls.

**A covering pane** (queue, offers and the rest): the
pane's heading, its subject line one step weaker, its close as a control at
the right of that line, and sections separated by `L` of space and a
`HAIRLINE` — never by a framed group.

## 6. Where it is asserted

`src/ui/theme.rs` and its adapter are under the 100% floor: the ladder, the
contrast floors, the softness bound, the six-and-no-seventh, the wire
readings and the type scale are `theme::tests`. Every pane assertion reads
the glyphs that reached the glass (`src/paint_probe.rs`), and the ink a run
was painted in is on the same read (`paint_probe::Seen::ink`), so *the
asking row is green* is a test rather than a picture. `make snapshots`
writes the kittest matrix under `target/snapshots/` for eyes; the pictures
that adopted this language are in the usability campaign's round-3 notes.
