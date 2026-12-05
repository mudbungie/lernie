+++
title = "Chat UX from the HollowPliers session: the ask box is removed, an unanswered working never folds, a running turn always says what it is doing, an opened call shows its whole input"
created = 1796444021
updated = 1796444030
claimant = "Bagpipes-lernie"
priority = 2
root_commit = "3efc0d263898c425a0ff2bb042938233e838f436"
+++
Operator notes, 2026-12-04, verbatim, after conversation dev/HollowPliers (20261204T060059Z-0d59675b) on the laptop seat:

> I'm not seeing the thinking or really any accessible "what is happening" while the model is doing. I just got "3 tool calls". There should be thinking, there should be invocations. I never got a final response back from the model at all. Then I got the popup "it is asking" window with the only option "seen". Remove this ENTIRELY. I don't want the multiselect shit. Models can just ask me questions. Bash tool call interface is good except that when expanded I don't get to see the whole command. I'd like to be shown the full "what ran".

What happened in that session (checked on disk): the turn made three bash calls, then steps 027 and 028 failed 3 attempts each on `HTTP transport: io: failed to lookup address information: Temporary failure in name resolution`. The transcript read carries no wound for that (yog ball, see below), so it ended on a tool result; the operator's next deposit ("respond?") made the turn read settled and the working folded to `+ 3 tool calls` with no answer under it. The only place the failure was said was the ask box.

## 1. Remove the ask box entirely
`src/ui/ask.rs`, `src/ui/ask/`, its keys (digits/arrows/Enter on an empty draft), `Standing::asking` if nothing else spends it, DESIGN §4.42 item 8 and every section that cites it, STYLE §5 *the ask*, the key bindings line `1 to 6`. Nothing stands between the transcript and the prompt. The queue pane (`/attention`) keeps its rows and acts and owns the choice list `ask::choices` held (one list, moved, not copied). A parked call is still said in the transcript (the live `held` row) and answered from the queue pane; the waiting count on the rule stays its door. Do not replace the box with another chooser.

## 2. An unanswered working never folds to the counted line
The counted line (`+ N tool calls · …`) is for a turn whose final prose stands. A working with no final model prose after it in its turn — the turn died, was stopped, or the operator spoke again first — stands open with its compact steps, as it did while running. Derive it from the turn's shape in the projection (`rows::role::settle` already walks each turn); no new stored state.

## 3. A running turn always says what it is doing
While the last turn runs (`rows::running`) and no row of it is in flight (no unanswered call, no streaming thought or prose) the pane shows nothing — which is most of the wall time when a provider sends no readable reasoning (HollowPliers' thinking blocks are all empty). Paint one live line at the transcript's foot for that gap, saying the fact the shape gives: the model is being waited on. Find out first whether the stream/roster already carries something more specific (an open response with empty halves, a tool-use being streamed) and say that instead where it does. Do not invent thinking text; bl-beb7's rule (no header over nothing on the committed read) stands.

## 4. An opened call shows its whole input
`rows::pair::head` elides the input at 60 characters and the rest is dropped, so a step opened whole still shows `bash("date; uptime\necho…)`. Keep the compact line as it is. Opened whole, and in flight, the card shows the complete input above the output, in the monospace family: for an object input whose first value is a string, that string as written (real newlines, not JSON-escaped); otherwise the input pretty-printed. Nothing elided, wrapped at the width it has.

## Docs
DESIGN §4.42 item 8, §4.45 item 5, §4.48 item 2 and STYLE §5 are amended in this ball; quote the ruling above. The phone mirror is a yog-android ball. The transcript-side statement of a failed step is yog's (a wound for a step that failed in band); lernie already paints wounds.