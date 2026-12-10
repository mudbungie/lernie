+++
title = "a sent message's row never retires when it was composed under a wound or an open response, or when a compaction moves the transcript: the mark is an index into a list whose virtual rows come and go"
created = 1796876922
updated = 1796876923
claimant = "SleetShovel"
priority = 2
root_commit = "3efc0d263898c425a0ff2bb042938233e838f436"
+++
DESIGN 4.45 item 4 (bl-ca3d). The record of a sent message keeps how many entries the transcript held when it was composed, and the read retires it on an operator delivery of the same words at an index past that count. The count is taken over the wire's rows, and three of those are virtual: the wound and the open response trail the list and vanish when the conversation moves, and a compaction marker stands for a whole span. So a message composed while the conversation is wounded (the common case: the remedy the wound names is typed into the box) is delivered at an index BELOW the recorded count, nothing ever matches, and the row stands at the end of the pane for the rest of the run, in body ink once acknowledged. An interrupt composed under an open response and any message whose transcript is compacted before the read are the same defect.

Fix: take the mark in committed entries, not rows. A wound and an open response stand for none, a compaction marker for the span it names, everything else for one; both the mark and the delivery's position are measured that way, so neither a vanished virtual row nor a squash moves one against the other. And give the record a fourth ending: an acknowledged record whose position a compaction has squashed past is retired, because the words can no longer come back as a row.

Pin: a message composed under a wound is retired by the read that carries it; one composed before a compaction likewise; an acknowledged one swallowed by a compaction is retired and an unacknowledged one stands.