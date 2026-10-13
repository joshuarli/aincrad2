# aincrad2

A single-player JRPG set inside a simulated MMORPG, a death game in the
floating castle of Aincrad, where almost everyone you meet is an autonomous
simulated *player*, not an NPC. They have beliefs that can be wrong, goals that
last weeks, promises they keep or break, friends, grudges, careers, and one life.
The human is mechanically just another one of them.

> The authored world is the grammar. The simulation writes the history.

## What you get

- Ten built floors and, on the standard run, 200 people living on three of them:
  cognition, knowledge, social commitments, the economy, guilds, renown, nerve,
  relationships and the bosses.
- Fights that are real fights, told from their logs.
- Runs that repeat: the same seed gives the same world, bit for bit.
- An offline HTML history of any run, and a way to play as one of its people.

## Get it running

You need [rustup](https://rustup.rs); the pinned Rust toolchain installs on first use.
Linux also needs `mold` for linking.

```
make setup     # once
make help      # everything else
make run       # simulate 90 days and write runs/run.*/history.html (SEED=n, DAYS=n)
make history   # re-render the newest run without simulating again
```

## Read and play a run

```sh
cargo run -p a2-worldlab -- run --seed 1 --output runs/seed-1
cargo run -p a2-worldlab -- summary runs/seed-1
cargo run -p a2-worldlab -- sample runs/seed-1 --alive 5 --dead 5 --why
cargo run -p a2-worldlab -- verify runs/seed-1
cargo run -p a2-worldlab -- play --as 0 --seed 1 --output runs/human
```

`worldlab --help` lists every command. Run output paths must be new directories.

## Working on aincrad2

Architecture, conventions and the design docs: [AGENTS.md](AGENTS.md).
