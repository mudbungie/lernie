+++
title = "Bottom bar: workspace dropdown with per-workspace gear, a divider on the left pane's edge, then the chat's own machine, provider, model, effort and options"
created = 1797907022
updated = 1797907023
claimant = "Unforeseen"
parent = "bl-bbfa"
root_commit = "3efc0d263898c425a0ff2bb042938233e838f436"
+++
Lane of the window-layout epic. The rule along the bottom becomes: the workspace dropdown (every workspace, a new row, a gear per workspace opening its settings), a vertical divider whose x is the left pane's right edge and moves with it, then the selected chat's machine, provider, model, effort and options as dropups labelled with their current value, then the state, spend, context, version and connection diagnostics at the far right. The five chat controls are per chat; the server accepts provider, model, effort and priority only per workspace per role today, so they sit behind one model-side seam that reads what the server already says about the conversation and stands the choosing rows down honestly until the wire carries per-conversation settings. The composer's model pill moves into this bar. Narrow widths shorten labels and fold the trailing controls into one more dropup. STYLE section 5 is amended.