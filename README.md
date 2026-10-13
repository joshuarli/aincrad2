# aincrad2

aincrad2 is a persistent shared JRPG realm simulation: simulated players and
externally controlled characters live by the same rules, make plans from imperfect
beliefs, form relationships and can die permanently. The authored world supplies the
rules; the simulation produces the history.

## Availability

The repository provides source and native laboratory tools, not a packaged game client
or binary download. Its local realm server is an operator tool, not a public service,
and the browser client is still planned. The current playable path is an offline
diagnostic run with `worldlab`.

If you have a `worldlab` executable, run and inspect a simulation like this:

```sh
worldlab run --seed 1 --day-cap 90 -o runs/seed-1
worldlab summary runs/seed-1
worldlab sample runs/seed-1 --alive 5 --dead 5 --why
worldlab history runs/seed-1
worldlab play --as 0 --seed 1 -o runs/human
```

Each run output path must be a new directory. `play` lets you control one character
inside a separate offline run; it does not join a live shared realm. `worldlab --help`
lists commands and options.

Source checkout setup and realm operation are documented in [OPERATIONS](docs/OPERATIONS.md).
The current design and development status are in [VISION](docs/VISION.md) and
[ROADMAP](docs/ROADMAP.md).

## License

The repository has no top-level license file or workspace license declaration.
