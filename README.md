# aincrad2

aincrad2 is a persistent shared JRPG realm simulation: simulated players and
externally controlled characters live by the same rules, make plans from imperfect
beliefs, form relationships and can die permanently. The authored world supplies the
rules; the simulation produces the history.

## Availability

The native tools are distributed as source; follow the [source setup](docs/OPERATIONS.md#try-the-laboratory-from-a-source-checkout)
to obtain `worldlab`. The local realm server is an operator tool, not a public service.
The active graphical client is the server-backed Tolbana MVP in `client/`, designed in
[TOLBANA-MVP](docs/TOLBANA-MVP.md); M1 provides the real 20-person realm and its gateway, M2 adds
the compiled Tolbana map, and M3 makes the claimed actor walk on the authoritative server path.
The old
[browser prototype](game/README.md) is historical: it uses captured and scripted data and does
not connect to a live realm. Offline play uses `worldlab`.

With Docker, Node and the pinned toolchain, the M2 realm is:

```sh
make mvp-release
make mvp-setup
make mvp-dev
make mvp-client
make mvp-smoke
```

`make mvp-client` serves the town on `127.0.0.1:5173`. `make mvp-reset` removes only that realm.
See [local operations](docs/OPERATIONS.md#tolbana-mvp-realm).

From the repository root after source setup, run and inspect a simulation:

```sh
target/iteration/worldlab run --seed 1 --day-cap 90 -o runs/seed-1
target/iteration/worldlab summary runs/seed-1
target/iteration/worldlab sample runs/seed-1 --alive 5 --dead 5 --why
target/iteration/worldlab history runs/seed-1
target/iteration/worldlab play --as 0 --seed 1 --day-cap 90 -o runs/human
```

Each run output path must be a new directory. `play` lets you control one character
inside a separate offline run. Open `runs/seed-1/history.html` to read the generated
history. `target/iteration/worldlab --help` lists commands and options; `help` inside
`play` lists the text commands.

## License

The repository has no top-level license file or workspace license declaration.
