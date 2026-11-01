# Browser prototype

**Historical, and removed.** The scripted browser prototype in `game/` was retired by
[D223](DECISIONS.md#d223--the-tolbana-mvp-is-a-server-backed-2d-jrpg) and its source, mocks,
screenshots, generators and fit checks were deleted at the Tolbana MVP's M8. This page keeps what it
was and what it proved. The active graphical client is `client/`, designed in
[TOLBANA-MVP](TOLBANA-MVP.md) and closed out in [TOLBANA-MVP-RESULTS](TOLBANA-MVP-RESULTS.md).
The files remain in git history under `game/`.

## What it was

A local, scripted browser prototype. It played captured scenarios through JavaScript state; it did
not connect to the Rust simulator, a live realm or the gateway. It used classic scripts and one `G`
global so it could open from a local file, and it carried its own mock screens, tutorial, battle
layout and test pages.

The implemented design was H, the Report Ledger, from the fourth review round. It kept the two
leaves, ribbons and sundial of the earlier F design, made the current decision visible with the day's
context beside it, and borrowed the report's typography, semantic colour and restrained rows. Place
illustrations had a reserved banner slot. [DESIGN-SYSTEM](DESIGN-SYSTEM.md) still owns that visual
language.

Its data came from `worldlab play` runs of the pack and from checked-in fixtures with provenance in
their headers. Some scenes used reference data beyond an external controller's observation, including
a native-player twin for the Mind screen; some world-end cases were never captured; capped fatigue
rows were adjusted from preceding observations. They were prototype fixtures, not proof of current
protocol behaviour.

## What it proved

- The report's visual language could carry a playable screen, not only a history page.
- A single place could show the decision, the day's context, the person and the world in one frame.
- Fit, clipping and reachable-content rules could be checked at 1280x720, 1440x900 and 1920x1080.
- A tutorial, a battle layout and a set of review mocks could be iterated without a server.

## What it could not prove

It had no network path, no canonical state, no authority, no multiplayer and no durability. It could
not show a real inhabitant making a decision, a real purchase, a second client, a reconnect or a
writer restart, and it could not be the product's source of truth. Those are the reasons D223
replaced it with the server-backed client.

## What remains

- [D223](DECISIONS.md#d223--the-tolbana-mvp-is-a-server-backed-2d-jrpg) records the direction and the
  replacement.
- [BACKLOG](BACKLOG.md#browser-prototype) keeps the open questions the prototype raised: the Mind
  view without a native plan, durable fight requests and deadlines, final observations and death
  detail, and capture breadth beyond the first three places.
- [TOLBANA-MVP](TOLBANA-MVP.md) and [TOLBANA-MVP-RESULTS](TOLBANA-MVP-RESULTS.md) record the client
  that replaced it.
