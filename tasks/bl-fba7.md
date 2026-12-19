+++
title = "Pane bodies: lay every slash pane as settings-style rows, and correct the strings that misdescribe where things run"
created = 1797649616
updated = 1797649617
claimant = "Unforeseen"
root_commit = "3efc0d263898c425a0ff2bb042938233e838f436"
+++
The pane heads were cleaned in bl-751f; the bodies are still stacked same-weight lines. Lay them as named rows (name, weaker description, control at the right, hairline between), grouped under section heads. Audit labels and the logic behind them: the flat-root channel is labelled as a server on this machine, which is false whenever the seat registered with a remote server.