+++
title = "Window layout, second pass: activity in the chat list, workspace and chat controls along the bottom, panes folded into preferences"
created = 1797907000
updated = 1797907000
root_commit = "3efc0d263898c425a0ff2bb042938233e838f436"
+++
Epic. The slash panes named after metaphors are retired as destinations of their own. Left bar: preferences gear and pin at the top, new, a filter, the chat list — each row carrying one attention mark, a ball count, an agent count and its title in fixed columns, with sub-agents under a triangle. Bottom: the workspace switcher, a divider aligned to the left pane's edge, then the chat's own machine, provider, model, effort and options. Right: a collapsing pane on the conversation with files and activity. Provider, model, effort and options are per chat, never per workspace; that half needs the server. Children land one by one.