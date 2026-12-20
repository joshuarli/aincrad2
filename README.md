# aincrad2

aincrad2 is a headless-first offline single-player JRPG in a deterministic
100-floor realm of one human and 9,999 autonomous simulated adventurers. They
live by the same rules, make plans from imperfect beliefs, form relationships
and can die permanently. The authored world supplies the rules; the simulation
produces the history. The high-level player contract and complete headless
playthroughs are development goals; graphical UI is deferred. See the
[roadmap](docs/roadmap.md) and [vision](docs/VISION.md).

## Availability

The native tools are distributed as source; follow the [source setup](docs/OPERATIONS.md#try-the-laboratory-from-a-source-checkout)
to obtain `worldlab`. Offline play uses `worldlab game`.

From the repository root after source setup, run and inspect a simulation:

```sh
target/iteration/worldlab run --seed 1 --day-cap 90 -o runs/seed-1
target/iteration/worldlab summary runs/seed-1
target/iteration/worldlab sample runs/seed-1 --alive 5 --dead 5 --why
target/iteration/worldlab history runs/seed-1
target/iteration/worldlab game --as 0 --seed 1
```

Each run output path must be a new directory. `game` lets you live one
person's life: `help` inside it lists the commands, and [the player contract](docs/protocol.md#11-one-persons-game-worldlab-game) covers JSON and built-in players. `play` is the turn-by-turn protocol client. Use text inspection for routine headless development. The existing HTML world
history is retained for optional personal viewing: render a saved run on demand
with the history command and open its generated history page. HTML generation
must stay off the routine headless path. `target/iteration/worldlab --help` lists commands and options (the other tools,
`a2-cardinal`, `a2-cards` and `battlelab`, print their reference the same way,
see [command-line help](docs/OPERATIONS.md#command-line-help)).

## License

The repository has no top-level license file or workspace license declaration.
