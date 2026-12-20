# aincrad2

aincrad2 is a headless-first offline single-player JRPG in a deterministic
100-floor realm of one human and 9,999 autonomous simulated adventurers. They
live by the same rules, make plans from imperfect beliefs, form relationships
and can die permanently. The authored world supplies the rules; the simulation
produces the history. The high-level player contract and complete headless
playthroughs are development goals after the immediate scope cleanup; graphical UI is deferred. See the
[roadmap](docs/roadmap.md) and [vision](docs/VISION.md).

## Availability

The native tools are distributed as source; follow the [source setup](docs/OPERATIONS.md#try-the-laboratory-from-a-source-checkout)
to obtain `worldlab`. The local realm server is an operator tool, not a public service.
The parked graphical prototype is the server-backed Tolbana MVP in `client/`, designed in
[TOLBANA-MVP](docs/SCENES.md) and closed out in
[TOLBANA-MVP-RESULTS](docs/TOLBANA-MVP-RESULTS.md): a real twenty-person realm in Tolbana, a
compiled 48x32 town, authoritative movement, NPC interaction, a real vendor, two browsers on one
realm, and recovery through a writer restart. The scripted browser prototype in `game/` was retired
by D223 and removed at the MVP's M8; [BROWSER-PROTOTYPE](docs/BROWSER-PROTOTYPE.md) keeps the
history. Offline play uses `worldlab`.

Historical prototype reproduction only (not active product development), with
Docker, Node and the pinned toolchain:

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
inside a separate offline run. Use text inspection for routine headless development. The existing HTML world
history is retained for optional personal viewing: render a saved run on demand
with the history command and open its generated history page. HTML generation
must stay off the routine headless path. `target/iteration/worldlab --help` lists commands and options (the other tools,
`a2-cardinal`, `a2-cards`, `a2-server`, `a2-gateway` and `battlelab`, print their reference the same way,
see [command-line help](docs/OPERATIONS.md#command-line-help)); `help` inside `play` lists the text commands.

## License

The repository has no top-level license file or workspace license declaration.
