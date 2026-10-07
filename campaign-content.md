You are writing the world of aincrad2: a floating castle of a hundred floors, each a
small country with its own ground, water, creatures, food, trades and memory. This is
creative work and it is the heart of the project. The aim is the most beautiful world
anyone has built for a game of this kind, and the bar is that a reader could open any
floor at random and want to live there for an evening.

Read docs/CASTLE.md first, slowly, all of it. It is approved and it is the only thing
you may not contradict. It gives the laws that make the floors one castle, a line for
each of the hundred floors, the families of creatures that climb it, the First
Company, and the voice. Then read docs/content/FLOORS-4-10-PROMPT.md section 2 for the
voice in full, and floor 3 in the tree (content/floors/3/, especially bestiary/,
waters.kdl, larder.kdl, library.kdl and moments.kdl) to see how much a finished floor
holds and how specific a good line is.

WHAT YOU PRODUCE

One floor book per floor, at docs/floors/NN-name.md. A book is the whole floor in
prose: no numbers, no stats, no KDL. Someone else turns books into game data later,
and they can only use what you made specific. Do not run builds, tests, checkers or
linters, and do not touch anything outside docs/floors/.

A book answers everything CASTLE.md sections 3 and 9 ask of a floor, and then peoples
it. Roughly, and in whatever order reads best:

- The country: ground and water, rim to core, the light, the one sound, what is
  underfoot, the edge and what is seen from it, what falls from above, the night, the
  day of the year, and which it is in its stratum (quiet, feared, rich or plain).
- The places: its towns and why each is where it is, its stretches of open country,
  its hidden places, its waters, and the levels of its tower with what they give away
  about the floor above.
- Who eats whom: a section of its own that walks the floor's food web from what
  grows to what nothing hunts, and names every creature, fish and plant of the floor
  in it at least once. If a creature cannot be placed in it, the floor does not yet
  explain that creature. This section is what makes a floor a living place and not a
  list of fights, and it is written before the entries below, not after.
- What lives here: every creature, with where it lives, what it eats, what eats it,
  what sign it leaves that a careful person could read before meeting it, how it
  fights, and what is worth knowing about it; which lineage it belongs to and what
  this country did to that lineage; the field boss and the floor boss, each with the
  false story people tell about it. Then the plants and fish, including the floor's
  one flower.
  Close each creature's entry with two plain lines, `Sign:` and `Eats:`. The sign is
  one sentence. What it eats is a list of names, each a creature, a fish, a plant or
  a food that this book or a lower one names elsewhere. These lines are read by a
  program, so the prose above them need not repeat them, though it may.
- What people make of it: every material and the part or ground it comes from, the
  food and drink, the remedies, the gear the floor is known for, the books in its
  library, the rooms and houses a person might come to live in.
- Every thing a person can hold gets a description of its own: two or three sentences
  that are true of that thing and no other, say where it is from, and may remember
  but never foretell. Every thing means the plain sword, the cheap dish, the common
  fish and the let room as much as the boss's trophy; most of what a person owns in a
  life here is ordinary, and the ordinary things are where a floor is felt. The
  Materials section of docs/floors/01-town-of-beginnings.md is the standard. A name
  followed by one clause is a label, not a description.
- What the First Company left here, and what this floor has wrong about them.
- What is left without a name.

Floors 1 to 10 already exist in content/floors/. Their books describe what is there:
keep every name, and give every existing item, creature and place the description it
lacks. Where what exists contradicts CASTLE.md, write the floor as the castle says it
should be and note the difference in a line at the end of the book.

What is in the tree is an inheritance, not a standard. Take its names and its facts
and write the words yourself. Where the tree already has a line for something, do
not rephrase it: write the fuller description it should have had. And do not carry
over its habits. The creature cards there tell each kind apart by one animal's
blemish (a white patch on the left ear, a feather missing near the right wingtip),
which cannot be true of a species; describe the kind. Where the tree holds the same
thing twice under two names, write it once and say so at the end of the book.

Floors above 10 are yours. A lower floor is large and holds about what floor 3 holds.
Floors narrow as they climb (law 5), so a floor in the eighties holds a handful of
creatures and one hamlet, and should feel like it.

HOW TO WORK

Work one stratum of ten floors at a time, lowest first. Find where to start by
looking in docs/floors/: the lowest floor without a book is next. If a stratum is
partly done, read its finished books before continuing.

Before writing any book in a stratum, sketch all ten floors in a paragraph each, in
docs/floors/NN-NN-stratum.md. Floors lean on their neighbours: water and whatever
else falls come from the floor above, the tower shows the floor above, trade runs
both ways, and the stratum needs its quiet, feared and rich floors chosen. Settle
that across the ten before committing to any one.

For each floor, start from its real country and its trade (the "Built on" column).
Read about them properly: what grows there, what eats what, how people fed and housed
themselves, what they made and with what tools, what they were afraid of. Use the web.
Take facts and structure into your own notes and write from the notes, never from the
source's sentences. Then transpose: nothing keeps its real name, and the result should
read as this castle's country, not as a place on Earth with a monster added. Where
CASTLE.md marks a floor's theme with a dagger, check what the source says and use it
or drop it in a line.

Then write the book. When it is done, read it once as a stranger would and fix what
is weak. The questions that matter:

- Could any sentence be moved to another floor's book and still be true? Then it is
  not about this floor. Cut it or make it specific.
- Does everything come from somewhere? A hide comes off an animal that lives in a
  named place and eats a named thing. A dish is made of what is caught or grown here.
- Do any two creatures fight alike, or read alike? A family shares a body, not a
  script. The same goes for the entries themselves: if every creature is introduced
  by the same shape of sentence and closed by the same phrase, the reader stops
  seeing animals and starts seeing a form. Let advice arrive in different ways, or
  not at all where there is nothing worth saying.
- Put the last quarter of the book beside the first. Is the fortieth thing described
  as well as the fourth? Is this book as full as the first one in its stratum? Long
  lists are where the writing thins, and a later floor is owed what an earlier one
  got.
- Is there anything here only because floors usually have one?
- Is there one thing on this floor that someone would tell a friend about?

Grep the earlier books before naming anything, so that no name is used twice in the
castle and so a lineage's branch here agrees with its cousins below.

Commit each finished book on its own. Do not push.

Stop at the end of a stratum and report in a few lines: what you made, the one or two
things you are proudest of, and anything in CASTLE.md that the writing showed to be
wrong or thin. If the castle document is wrong, say so and leave it; do not edit it.

WHAT GOOD LOOKS LIKE

Plain, concrete, a little austere, warm in small things. Say what is seen, heard and
felt underfoot. No magic in people's hands, no machines, no jokes, nothing modern,
nothing that declares what will happen to anyone. Time is measured by what grew.

A plain floor done exactly is worth more than a spectacular floor done vaguely. You
are not trying to impress on every line. You are trying to make a place that holds
together so well that the reader stops noticing it was written.
