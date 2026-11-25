+++
title = "Drop the hard-coded server entry at the head of the machine menu once the server makes no model call of its own"
created = 1795582751
updated = 1795582751
root_commit = "3efc0d263898c425a0ff2bb042938233e838f436"
tags = ["feature"]
+++
yog bl-782f deletes the server's own inference path: a model call runs only on a registered machine's row. The machine menu still lists a server entry first, unconditionally (the dropup's machine rows and the roles reply's reading of an unqualified row). Remove the entry, its label constant and the doc that describes it. Land after the server release that carries bl-782f.

Tested by: the menu lists only machines; no label for a server entry remains.