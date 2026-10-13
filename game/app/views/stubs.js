/* views/stubs.js: the screens a later lane owns, standing in so every nav item and link goes somewhere and says so.

   To build one: in your own file under views/ assign  G.views.<id> = (s, route) => ({ main, right })  (see router.js for the
   contract). Load it after this file in index.html; your view replaces the stub and the nav stops marking the item unbuilt.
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
        explore: ['Explore', '06-explore', 'Whether to go looking for hidden ways.'],
        realm: ['The realm', '42-the-realm', 'Nothing: the one read-only screen, the world as a person may know it.'],
        end: ['The run’s end', '13-run-end', 'Nothing: it tells how the run stopped.'],
    };
    G.stubs = {};
    for (const [id, [title, mock, decides]] of Object.entries(SPEC)) {
        const view = (s) => ({ title, main: ui.stub(id, title, decides, mock), right: html`<section class="section"><h2>Not built yet</h2><p class="detail">${title} is owned by a later lane. The nav keeps its place; the core loop (the place, travel, hunt, fight, result, rest, journal) is whole around it.</p></section>` });
        G.stubs[id] = { title, mock, decides, view };
        G.views[id] = view;
    }
    // The end of a life. A lane draws 12-death.html and 13-run-end.html; until then it tells the facts and offers a new life.
    const death = (s) => {
        const d = s.dead || {};
        return {
            bare: true, title: 'Fallen',
            main: html`<article class="sheet endpage"><p class="kind">${G.fmt.stamp(d.t || s.t)} · ${G.data.names[d.where] || ''}</p>
                <h1 class="display">${ui.ref('player', G.data.me.name, { tier: 0, gone: true })}</h1>
                <p class="lede">${G.data.me.name} fell${d.by ? ' to a ' + d.by.toLowerCase() : ''}. The seat is closed and the name goes on the Monument of Life.</p>
                ${ui.facts([['Level', String(d.level || s.level)], ['Experience', G.fmt.n(d.xp || s.xp)], ['Hours lived', G.fmt.n(Math.round(((d.t || s.t) - G.data.start.t) / 60))], ['Col held', G.fmt.n(s.col)]])}
                <div class="now"><div class="say">This screen is a stand-in: the end screens are not built yet.</div><div class="detail">Dying here is dying for real. Reset deals you a person again.</div>
                <div class="answers"><button type="button" class="btn" data-do="reset">Be dealt again</button><a class="btn quiet" href="12-death.html">See the static mock</a></div></div></article>`,
        };
    };
    G.stubs.death = { title: 'Death', mock: '12-death', decides: 'Nothing: it tells.', view: death };
    G.views.death = death;
})();
