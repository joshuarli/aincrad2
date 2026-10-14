/* smoke-self.js: this lane's scripted checks (You, Pack, Shop, Policy, Make, Home), loaded by test.html after smoke.js. Prints PASS/FAIL lines and
   one "SELF SMOKE: n passed, m failed" line into the same output. Every number below is one the real plays printed (see data-self.js's header). */
(function () {
    'use strict';
    // Run after smoke.js has finished and printed its summary: this file draws every screen of its lane, and the hash changes that does arrive late.
    setTimeout(run, 700);
    function run() {
    const G = window.G, out = document.getElementById('out');
    let passed = 0, failed = 0;
    const check = (name, ok, extra) => { if (ok) passed++; else failed++; out.insertAdjacentHTML('beforeend', `<span class="${ok ? '' : 'fail'}">${ok ? 'PASS' : 'FAIL'} self: ${name}${ok ? '' : ' ' + (extra === undefined ? '' : JSON.stringify(extra))}</span>\n`); };
    const fresh = () => { try { sessionStorage.removeItem('aincrad-prototype-v1'); } catch (e) { /* none */ } G.state = G.fresh(); G.boot(G.state); G.paused = true; G.act('take-seat', {}); location.hash = '#/here'; };
    const act = (n, a) => G.act(n, a);
    const S = () => G.state;
    const edit = (f) => { f(G.state); G.save(); };
    const held = (n) => S().pantry.concat(S().pack).filter((e) => e.item === n).reduce((t, e) => t + e.qty, 0);
    const GEN = 'tob-general', GROCER = 'town-of-beginnings-grocer', TAVERN = 'town-of-beginnings-tavern';
    const screen = (name) => { location.hash = '#/' + name; G.render(); return document.getElementById('app'); };
    const stage = (name) => screen(name).querySelector('main.stage').textContent;
    let r;
    // The core smoke leaves a run in a state it still looks at (a screen, a tooltip about to open); this file hands it back as it found it.
    const found = { state: JSON.stringify(G.state), hash: location.hash, paused: G.paused };

    // ---- You: skills, slots
    fresh();
    r = act('set-skill-slot', { slot: 1, skill: 'mixing' });
    check('slot 2 takes mixing at level 1', r.ok && S().self.slots[1].skill === 'mixing');
    r = act('set-skill-slot', { slot: 2, skill: 'searching' });
    check('the third slot is closed at level 1 (invalid-params, as the sim answered)', !r.ok && r.failure.kind === 'invalid-params' && /level 2/.test(r.failure.text), r.failure);
    r = act('set-skill-slot', { slot: 1, skill: 'combat' });
    check('a skill already slotted cannot go in another slot', !r.ok && r.failure.kind === 'invalid-params');
    edit((s) => { s.level = 2; });
    r = act('set-skill-slot', { slot: 2, skill: 'searching' });
    check('the third slot opens at level 2', r.ok && S().self.slots[2].skill === 'searching');
    r = act('set-skill-slot', { slot: 0, skill: 'smithing' });
    check('replacing combat in slot 1 is allowed and says what is erased', r.ok && S().self.slots[0].skill === 'smithing' && /replacing Combat/.test(S().feed[S().feed.length - 1].text), S().feed[S().feed.length - 1]);

    // ---- Shop and Pack: buy, equip, refusals
    fresh();
    r = act('buy', { vendor: GEN, item: "Novice's Traveling Cloak", qty: 1 });
    check('the cloak costs 150 of 300 col and lands in the pack at durability 60', r.ok && S().col === 150 && S().pack.some((e) => e.item === "Novice's Traveling Cloak" && e.wear === 60), S().pack);
    r = act('equip', { item: "Novice's Traveling Cloak" });
    check('equip puts it on the torso and takes it out of the pack', r.ok && S().equipment.torso === "Novice's Traveling Cloak" && !S().pack.length && S().self.armorWear.torso === 60);
    r = act('buy', { vendor: GEN, item: 'Hunting Bow', qty: 1 });
    r = act('buy', { vendor: GEN, item: 'Linen Bandage', qty: 1 });
    check('a purchase beyond the purse is insufficient-col and spends nothing', !r.ok && r.failure.kind === 'insufficient-col' && S().col === 10 && held('Linen Bandage') === 0, r.failure);
    r = act('buy', { vendor: GEN, item: 'Table Wine', qty: 1 });
    check('a vendor sells only what it stocks (missing-items)', !r.ok && r.failure.kind === 'missing-items');
    r = act('buy', { vendor: 'nowhere', item: 'Flour', qty: 1 });
    check('a merchant not standing here is not-allowed-here', !r.ok && r.failure.kind === 'not-allowed-here');
    r = act('sell', { vendor: GEN, item: "Recruit's Practice Blade", qty: 1 });
    check('the blade in hand is not for sale (missing-items, as the sim answered)', !r.ok && r.failure.kind === 'missing-items' && S().col === 10);
    edit((s) => { s.col = 5000; });
    act('buy', { vendor: GEN, item: "Recruit's Practice Blade", qty: 1 });
    r = act('sell', { vendor: GEN, item: "Recruit's Practice Blade", qty: 1 });
    check('a spare blade sells back for 25 col', r.ok && S().col === 5000 - 100 + 25 && held("Recruit's Practice Blade") === 0, S().col);
    check('a purchase of 100 col then 25 back leaves the pack empty again', S().pack.every((e) => e.item !== "Recruit's Practice Blade"));

    // ---- pack places: 3 bandages a place, then no room
    fresh(); edit((s) => { s.col = 5000; });
    act('buy', { vendor: GEN, item: 'Linen Bandage', qty: 11 });
    check('11 bandages take 4 places, with the draughts 5 of 8 (the sim printed used 6 with a snare too)', G.packPlaces(S()).used === 5, G.packPlaces(S()));
    act('buy', { vendor: GEN, item: 'Wire Snare', qty: 1 });
    check('a snare is one more place: 6, as the sim printed', G.packPlaces(S()).used === 6);
    r = act('buy', { vendor: GEN, item: 'Field Medkit', qty: 9 });
    check('stuff that does not fit is refused no-room and spends nothing', !r.ok && r.failure.kind === 'no-room' && S().col === 5000 - 220 - 30, [r.failure, S().col]);
    r = act('buy', { vendor: GEN, item: 'Field Medkit', qty: 3 });
    check('what fits is bought (3 medkits take a place)', r.ok && G.packPlaces(S()).used === 7);
    r = act('buy', { vendor: GROCER, item: 'Flour', qty: 1 });
    r = act('buy', { vendor: GROCER, item: 'Salt', qty: 1 });
    check('the grocer lets food in without asking for room, as the sim did (the pack may go past its places)', r.ok && G.packPlaces(S()).used === 9 && held('Salt') === 1, G.packPlaces(S()));

    // ---- repair and tempering
    fresh(); edit((s) => { s.col = 500; s.weaponWear = 60; });
    r = act('repair', { vendor: TAVERN, target: 'weapon' });
    check('a shop mends to 85 of 100 for 20 col', r.ok && S().weaponWear === 85 && S().col === 480, [S().weaponWear, S().col]);
    r = act('repair', { vendor: TAVERN, target: 'weapon' });
    check('a second mend changes nothing but still costs the fee (npc-service at 93 did exactly that)', r.ok && S().weaponWear === 85 && S().col === 460);
    r = act('upgrade', { vendor: GEN });
    check('a temper is asked only of a smith', !r.ok && r.failure.kind === 'not-allowed-here', r.failure);
    edit((s) => { s.loc = 6; s.stood.push(6); s.pack.push({ item: 'Boar Hide', qty: 10 }, { item: 'Wolf Pelt', qty: 10 }); s.col = 40; });
    r = act('upgrade', { vendor: 'tolbana-smith' });
    check('the temper needs 50 col (insufficient-col)', !r.ok && r.failure.kind === 'insufficient-col', r.failure);
    edit((s) => { s.col = 200; s.pack = s.pack.filter((e) => e.item !== 'Boar Hide' && e.item !== 'Wolf Pelt'); });
    r = act('upgrade', { vendor: 'tolbana-smith' });
    check('the temper needs 4 hide (missing-items)', !r.ok && r.failure.kind === 'missing-items', r.failure);
    edit((s) => { s.pack.push({ item: 'Boar Hide', qty: 10 }); });
    r = act('upgrade', { vendor: 'tolbana-smith' });
    check('the smith tempers the blade to +1 for 50 col and 4 hide, as the sim did', r.ok && S().self.plus.weapon === 1 && S().col === 150 && S().pack.find((e) => e.item === 'Boar Hide').qty === 6, [S().col, S().pack]);
    r = act('upgrade', { vendor: 'tolbana-smith' });
    check('the +2 quote ("unlikely", 4 bone) was never tried, so the prototype says so', !r.ok && r.failure.kind === 'not-allowed-here' && /never tried/.test(r.failure.text), r.failure);

    // ---- use, belt, the policy reflex
    fresh();
    edit((s) => { s.hp = 300; });
    r = act('use', { item: 'Herbal Draught' });
    check('a draught gives back 150 health and takes one from the belt and the pantry together', r.ok && S().hp === 450 && S().belt[0].qty === 1 && S().pantry.find((e) => e.item === 'Herbal Draught').qty === 1, [S().hp, S().belt, S().pantry]);
    check('the body is busy with it: draught-sick', S().conditions.some((c) => c.key === 'draught-sick'));
    r = act('use', { item: 'Herbal Draught' });
    check('a second draught on top gives back three tenths (45)', r.ok && S().hp === 480 && S().belt.length === 0, [S().hp, S().belt]);
    r = act('use', { item: 'Herbal Draught' });
    check('using what is not held is missing-items', !r.ok && r.failure.kind === 'missing-items');
    r = act('set-policy', { tavern_talk: 5 });
    check('tavern_talk above four is invalid-params', !r.ok && r.failure.kind === 'invalid-params');
    r = act('set-policy', { tavern_talk: 3, potion_below: 600, share: 'guarded', lodging: 'rough' });
    check('set-policy takes the seven fields at once', r.ok && S().policy.tavern_talk === 3 && S().policy.potion_below === 600 && S().policy.share === 'guarded' && S().policy.lodging === 'rough', S().policy);
    r = act('set-policy', { potion_below: 1001 });
    check('a threshold past a thousand is invalid-params', !r.ok && r.failure.kind === 'invalid-params');

    fresh(); act('travel', { to: 1 });
    act('set-policy', { fights: 'habit', potion_below: 600 });
    edit((s) => { s.hp = 150; });
    r = act('hunt', { hours: 1 });
    check('a hunt left to habit that ends below the drink threshold drinks a draught', r.ok && S().result && S().result.drank && S().hp > 150 && held('Herbal Draught') === 1 && S().feed.some((f) => /habit drank/.test(f.text)), [S().result, S().hp]);
    fresh(); act('travel', { to: 1 });
    act('set-policy', { fights: 'habit', potion_below: 0 });
    edit((s) => { s.hp = 150; });
    act('hunt', { hours: 1 });
    check('with the threshold at 0 the habit does not drink', !S().result.drank && held('Herbal Draught') === 2);
    fresh(); act('travel', { to: 1 });
    act('hunt', { hours: 1 });
    act('battle-move', { ability: 'drink-draught' });
    check('a draught drunk in a fight leaves the pantry as well as the belt', !S().fight || held('Herbal Draught') <= 1, held('Herbal Draught'));

    // ---- Make: plain fare
    fresh();
    r = act('make', { recipe: 'sugar-toast' });
    check('cooking without the ingredients is missing-items', !r.ok && r.failure.kind === 'missing-items');
    ['Flour', 'Butter', 'Sugar'].forEach((n) => act('buy', { vendor: GROCER, item: n, qty: 1 }));
    const t0 = S().t, c0 = S().col;
    r = act('make', { recipe: 'sugar-toast' });
    check('sugar toast takes 20 minutes and 2 col and puts 4 servings, grade 1, in the pantry', r.ok && S().t === t0 + 20 && S().col === c0 - 2 && S().pantry.find((e) => e.item === 'Butter and Sugar Toast' && e.grade === 1).qty === 4, [S().t - t0, c0 - S().col, S().pantry]);
    check('the ingredients are used up', held('Flour') === 0 && held('Butter') === 0 && held('Sugar') === 0);
    r = act('consume', { item: 'Butter and Sugar Toast' });
    check('eating a serving sets Well fed at the dish’s grade', r.ok && held('Butter and Sugar Toast') === 3 && S().conditions.some((c) => c.key === 'well-fed' && c.grade === 1), S().conditions);
    r = act('make', { recipe: 'plain-stew' });
    check('a dish from a book is not plain fare', !r.ok && r.failure.kind === 'invalid-params');
    r = act('travel', { to: 1 });
    act('buy', { vendor: GROCER, item: 'Eggs', qty: 1 });
    fresh(); edit((s) => { s.col = 100; }); act('buy', { vendor: GROCER, item: 'Eggs', qty: 2 }); act('travel', { to: 1 });
    r = act('make', { recipe: 'boiled-eggs' });
    check('the campfire at West Field is free', r.ok && S().col === 100 - 14 && held('Boiled Eggs') === 4, [S().col, S().pantry]);
    r = act('make', { recipe: 'sugar-toast' });
    check('a kitchen is not at the campfire’s ground (not-allowed-here)', !r.ok && r.failure.kind === 'not-allowed-here');

    // ---- Home: rent, store, move out
    fresh();
    r = act('rent', { dwelling: 18 });
    check('a lease of 1,600 col is insufficient-col', !r.ok && r.failure.kind === 'insufficient-col');
    r = act('rent', { dwelling: 7 });
    check('the Church Dormitory is 30 col now and paid through day 6', r.ok && S().col === 270 && S().self.home.paidThrough === 6 && S().self.home.name === 'The Church Dormitory', S().self.home);
    r = act('rent', { dwelling: 12 });
    check('a second home is invalid-params (as the sim answered)', !r.ok && r.failure.kind === 'invalid-params');
    edit((s) => { s.pack.push({ item: 'Wire Snare', qty: 1 }); });
    r = act('stow', { item: 'Wire Snare', qty: 1 });
    check('goods go into the home’s store', r.ok && S().self.home.store.length === 1 && !S().pack.some((e) => e.item === 'Wire Snare'));
    r = act('move-out', {});
    check('moving out with goods stored is refused', !r.ok && r.failure.kind === 'not-allowed-here');
    act('take', { item: 'Wire Snare', qty: 1 });
    check('goods come back out of the store', held('Wire Snare') === 1 && S().self.home.store.length === 0);
    r = act('move-out', {});
    check('moving out gives the home up and refunds nothing', r.ok && S().self.home === null && S().col === 270);
    r = act('stow', { item: 'Wire Snare', qty: 1 });
    check('with no home nothing can be stowed', !r.ok && r.failure.kind === 'not-allowed-here');

    // ---- the screens draw, and their buttons are acts
    fresh();
    for (const name of ['you', 'pack', 'shop', 'policy', 'make', 'home']) {
        const text = stage(name), app = screen(name);
        check(`the ${name} screen draws (the folio: ribbons and two leaves, no failure)`, !!app.querySelector('.ribs') && !!app.querySelector('.verso') && text.length > 20 && !/This screen broke|not built yet/.test(app.textContent), text.slice(0, 120));
        check(`the ${name} screen is a ported page: it names its kind and heading itself`, app.classList.contains('ported') && !!app.querySelector('.recto .kind') && !!app.querySelector('.recto h1'));
    }
    screen('you');
    const you = document.querySelector('#app .recto');
    check('You is the player sheet: facts, the life, four lanes, the closest, what was dealt', you.querySelectorAll('.facts:not(.wide) > div').length === 6 && !!you.querySelector('.liferow') && you.querySelectorAll('svg.lanes text').length >= 8 && !!you.querySelector('[data-key="closest"]') && /Heavy-footed/.test(you.textContent) && /Aptitudes/.test(you.textContent), you.textContent.slice(0, 160));
    check('the body is the left leaf: seven temperaments with their poles and the day', document.querySelectorAll('#app .verso .temper .tr').length === 7 && /Craven/.test(document.querySelector('#app .verso').textContent) && !!document.querySelector('#app .verso .diary'), document.querySelectorAll('#app .verso .temper .tr').length);
    check('every trait on the sheet carries its card and sheet', document.querySelectorAll('#app .recto [data-ref^="trait:"]').length === 13, document.querySelectorAll('#app .recto [data-ref^="trait:"]').length);
    check('the life row says how the life began, with the whole life one button away', /Took the seat at Town of Beginnings/.test(document.querySelector('#app .liferow').textContent));
    document.querySelector('#app [data-ref="fold:all:you-skills"]').click();
    check('All 12 skills opens a window of the twelve skills, each with its three slot buttons, nothing hidden', document.querySelectorAll('.modal .skrow').length === 12 && document.querySelectorAll('.modal .skrow [data-act="set-skill-slot"]').length === 36, document.querySelectorAll('.modal .skrow').length);
    const slotBtn = document.querySelector('.modal .skrow [data-args*="mixing"][data-args*=\'"slot":1\']');
    slotBtn && slotBtn.click();
    check('choosing a skill for a slot in that window slots it and closes the window', S().self && S().self.slots[1] && S().self.slots[1].skill === 'mixing' && !document.querySelector('.modal-layer:not(.closing)'), S().self);
    check('the lanes keep a history of level, purse, stress and fatigue', S().self.hist.length >= 1 && S().self.hist[0].length === 5, S().self.hist);
    screen('shop');
    const vtabs = document.querySelectorAll('#app .tabs.vendors button');
    check('Shop opens on the general store with three vendor tabs (tavern, grocer, general)', vtabs.length === 3 && /The general store/.test(document.querySelector('#app .tabs.vendors button.on').textContent), vtabs.length);
    check('the sorts of ware are always-visible tabs, with the wares as a ledger of rows and one All button', document.querySelectorAll('#app .tabs.cats2 button').length >= 4 && document.querySelectorAll('#app .wares .go.item').length >= 6 && /All 29 wares/.test(stage('shop')), document.querySelectorAll('#app .wares .go.item').length);
    vtabs[2].click();
    check('a tab shows the grocer’s wares', /The grocer/.test(document.querySelector('#app .tabs.vendors button.on').textContent) && /All 30 wares/.test(stage('shop')));
    document.querySelector('#app main [data-ref^="fold:all:shop-all"]').click();
    check('All 30 wares opens every ware of the counter with its name card and its price', document.querySelectorAll('.modal .go.item').length === 30 && !!document.querySelector('.modal [data-ref="item:Flour"]') && !!document.querySelector('.modal [data-act="buy"][data-args*="Flour"]'), document.querySelectorAll('.modal .go.item').length);
    const c1 = S().col;
    [...document.querySelectorAll('.modal [data-act="buy"]')].find((b) => /Flour/.test(b.dataset.args)).click();
    check('tapping the price buys, and the purse and pack update in the foot', S().col === c1 - 4 && held('Flour') === 1 && /296/.test(document.querySelector('#app .recto .foot').textContent), S().col);
    edit((s) => { s.col = 1; });
    G.ui.state['tab:vendor'] = 'tob-general'; G.ui.state['tab:shopcat'] = 'consumable'; screen('shop');
    [...document.querySelectorAll('#app main [data-act="buy"]')].find((b) => /Herbal Draught/.test(b.dataset.args)).click();
    check('a tap on a ware too dear shows the refusal where it was tried', /short|have 1/.test(stage('shop')), stage('shop').slice(0, 200));
    screen('policy');
    document.querySelector('#app main [data-act="set-policy"][data-args*="by-hand"]').click();
    check('Policy: a tap on By hand sets fights and the choice follows', S().policy.fights === 'by-hand' && !!document.querySelector('#app main .choice button.on[data-args*="by-hand"]'));
    document.querySelector('#app main [data-act="set-policy"][data-args*=\'"tavern_talk":4\']').click();
    check('Policy: the tavern talk choice sets the field', S().policy.tavern_talk === 4);
    check('Policy: all seven choices are lines with every answer visible', document.querySelectorAll('#app main .polrows .go').length === 7 && document.querySelectorAll('#app main .polrows .pc').length >= 20);
    edit((s) => { s.col = 500; });
    screen('home'); document.querySelector('#app main [data-act="rent"][data-args*=\'"dwelling":7\']').click();
    check('Home: Rent takes the dormitory and the title says where you live', S().self.home && /Church Dormitory/.test(document.querySelector('#app main h1').textContent), document.querySelector('#app main h1').textContent);
    check('every dwelling is a name with a card and a sheet', document.querySelectorAll('#app main .dwellings [data-ref^="dwelling:"]').length === 9, document.querySelectorAll('#app main .dwellings [data-ref^="dwelling:"]').length);
    screen('pack');
    check('Pack shows the worn blade, the belt places and what is carried as lines', !!document.querySelector('#app .recto [data-ref="item:Recruit\'s Practice Blade"]') && /Herbal Draught ×2/.test(stage('pack')) && document.querySelectorAll('#app .recto .slots .row').length >= 7, stage('pack').slice(0, 200));
    check('the Pack shows Shop and Make as visible lines (no More)', !!document.querySelector('#stage a[href="#/shop"]') && !!document.querySelector('#stage a[href="#/make"]') && !document.querySelector('#app .more-tile'));
    check('the belt is a ledger row on the left for each thing hung, with its places in the head', document.querySelectorAll('#app .verso [data-key="belt"] .row').length === 1 && /1 of 4 places/.test((document.querySelector('#app .verso [data-key="belt"] .lh') || {}).textContent || ''));
    check('Policy, Mind, Knowledge and Home are ribbons (the You screen has no More tray)', ['policy', 'mind', 'knowledge', 'home'].every((r) => !!document.querySelector(`#app .ribs [href="#/${r}"]`)) && !document.querySelector('#app .more-top'));

    // ---- the smith's quote is on the smith's tab only
    fresh();
    screen('shop');
    check('the temper quote is not on the town’s shop screen', !document.querySelector('#app [data-act="upgrade"]'));
    edit((s) => { s.loc = 6; s.stood.push(6); s.pack.push({ item: 'Boar Hide', qty: 10 }); });
    G.ui.state['tab:vendor'] = 'tolbana-smith'; G.ui.state['tab:shopcat'] = 'mend'; screen('shop');
    check('at Tolbana the smith’s tab holds the +1 temper', !!document.querySelector('#app [data-act="upgrade"]') && /4 hide/.test(document.querySelector('#app [data-act="upgrade"]').textContent) && /50 col/.test(document.querySelector('#app [data-act="upgrade"]').textContent));
    G.ui.state['tab:vendor'] = null; G.ui.state['tab:shopcat'] = null;

    out.insertAdjacentHTML('beforeend', `\nSELF SMOKE: ${passed} passed, ${failed} failed\n`);
    G.state = JSON.parse(found.state); G.paused = found.paused; G.save();
    if (location.hash !== found.hash) location.hash = found.hash;
    G.render();
    }
})();
