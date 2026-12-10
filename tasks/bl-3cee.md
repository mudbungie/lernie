+++
title = "a sent message folded into a compaction never retires: the pending row hangs at the transcript's end forever"
created = 1796876878
updated = 1796876881
claimant = "Swam"
priority = 2
root_commit = "3efc0d263898c425a0ff2bb042938233e838f436"
tags = ["bug"]
+++
The seat's sent record (src/ui/model/sent.rs, bl-ca3d) is retired only when a committed delivery past Sent::after carries the same words. When the server compacts a span holding that delivery, the transcript answers a compacted virtual row in its place, no delivery ever matches, and the operator's words stand in the pending ink at the end of the conversation permanently. Seen on a conversation whose second user message was folded by an every-20-commits compaction four minutes after it was sent. Fix: a compaction covering entries past the record's point carries it as surely as a delivery does, and the record retires.