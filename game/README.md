# Browser prototype

Explore Aincrad through a scripted browser prototype: take a seat, travel,
hunt, fight, manage a pack and meet people. Its scenes use captured simulation
output and the content pack. It runs locally and does not connect to a live
realm or generate new simulation runs.

## Open it

Open [index.html](index.html) in a desktop browser with JavaScript enabled.
No package installation or build is needed. Alternatively, from the repository
root, serve the folder with Python:

```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory game
```

Then open [localhost:8000](http://127.0.0.1:8000/). The interface is designed for
desktop viewports of 1280×720 and larger.

## Play

Take a seat to begin the first-day tutorial. **Help ?** in the footer can
restart or turn off the tutorial and lists the keyboard controls. Escape
closes a sheet or pauses the tutorial; Tab moves between controls.

The current life is saved for this browser tab. **Begin again** resets it;
tutorial progress is saved separately and can be restarted through **Help ?**.
If the browser refuses local storage, progress lasts only while the page stays
open.

The available scenarios and captured outcomes are limited. Some screens use
reference scenarios rather than an external player's current observation, so
the prototype is not a demonstration of every feature or rule in the current
simulator. For actual simulation runs and the text client, use the
[main README](../README.md).

## Static screen references

[The contact sheet](screens.html) shows the static mockups.
[The mock browser](mocks.html) lets you browse them. These are design references;
[index.html](index.html) is the interactive prototype.
