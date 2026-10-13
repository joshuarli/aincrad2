/* views/stubs.js: the screens a later lane owns, standing in so every nav item and link goes somewhere and says so.

   To build one: in your own file under views/ assign  G.views.<id> = (s, route) => ({ title, kind, heading, plate, left, main })  (see router.js and
   README.md, 'Folio', for the contract). Load it after this file in index.html; your view replaces the stub and the nav stops marking the item unbuilt.
   The static mock each stub names is the visual reference: its notes say what the screen decides and the protocol it maps to.
   Screens that need a rule the core loop does not have add an act with G.defineAct (state.js) and the captured data they need
   with scripts/visual/game_capture.py (data.js is generated; never edit it by hand). */
(function () {
    'use strict';
    const G = window.G, ui = G.ui, { html } = ui;
    const SPEC = {
        you: ['You', '20-you', 'Whether to rest now, and what to do with the skill slots.'],
        pack: ['Pack', '21-pack', 'Whether the worn blade is worth a trip to a shop; what to drink or equip.'],
        shop: ['Shop', '22-shop', 'What to buy, sell or repair at a vendor of the town (here.vendors; acts buy, sell, npc-service).'],
        policy: ['Policy', '23-policy', 'How much of the person’s life is left to habit.'],
        make: ['Make', '24-make', 'What to cook or craft at a station.'],
        home: ['Home', '25-home', 'Whether to take a place of one’s own.'],
        people: ['People', '30-people', 'Nothing at once; whom to turn to.'],
        messages: ['Messages', '31-messages', 'Whether to accept or refuse the proposal that closes first.'],
        tavern: ['The tavern', '32-tavern', 'Which session to sit, how freely to talk, and whether to say anything oneself.'],
        knowledge: ['What you know', '33-knowledge', 'What to trust before acting on it.'],
        mind: ['Mind', '34-mind', 'Whether anything acts for the person when they do not answer.'],
        propose: ['Propose', '36-propose', 'What to ask of a person, then the terms.'],
    };
    G.stubs = {};
    for (const [id, [title, mock, decides]] of Object.entries(SPEC)) {
        const view = (s) => ({ title, main: ui.stub(id, title, decides, mock) });
        G.stubs[id] = { title, mock, decides, view };
        G.views[id] = view;
    }
})();
