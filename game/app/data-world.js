/* data-world.js: the real data the world screens need beyond data.js. Nothing here is invented: each table is a row of what a real run printed.

   Provenance (commands run from the repo root; `W=target/debug/worldlab`, the same release data.js was captured against):
     explore  printf 'travel 1\nexplore\nexplore\nexplore\nexplore\nexplore\njournal 6\nquit\n' | $W play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9 [--json]
              and the same with `travel 5` (East Hills). Each row is one `explore`: the "Last action explore" line (minutes, encounters won, damage, col, XP,
              loot, what it learned), the injuries it added (`--json` self.injuries, part_name/severity/wound/mends relative to the end of the action), the
              fatigue and weapon wear it cost, and the journal lines it wrote ("found the Rim at West Field", "pushed into unmapped ground ..."). The verb takes
              no parameters and always took two hours. `explore` in the town answered not-allowed-here and spent nothing. No hidden way was ever found: the
              map stayed "2 places stood in, 12 ways known"; what it found was a view (the belief vista(...), then the pastime "A walk to a view (7)").
              Fatigue on the last row of each ground ran into the ceiling in the capture, so those rows carry the two-hour cost of the rows before.
     record   the public record of a death: `target/iteration/worldlab bio runs/ref/30d 0` (Agil: "Day 26 · A Windwasp killed them in Windcut Shelf.") and the
              death sheet of the history page of that run (.work/vis/page-30d.html, shot as game/12-death.html): nine mourned, three wakes, the place left to Shun Inoue.
              It is the public record the dead leave, shown to a person only after their own end; it is never knowledge the person had.
     run end  the boss sheet of the same run (game/13-run-end.html): Illfang the Kobold Lord fell on day 25. The all-dead and stalled endings are the engine's
              definitions (docs/protocol.md run_end; the stalled rule is 120 days after the first floor opened, 75 for each later one); neither occurred in a real run.
*/
(function () {
    'use strict';
    const G = window.G;
    G.data = G.data || {};
    const learnedWest = [
        'zone-material(West Field (1), Wolf Pelt) is 10: certain, new; seen', 'zone-material(West Field (1), Boar Hide) is 10: certain, new; seen',
        'zone-material(West Field (1), Wolf Fang) is 10: certain, new; seen', 'monster-technique(Frenzy Boar) is yes: certain, new; seen', 'vista(West Field (1)) is yes: certain, new; seen',
    ];
    const learnedEast = [
        'zone-venom(East Hills (5)) is yes: certain, new; seen', 'zone-material(East Hills (5), Wasp Chitin) is 10: certain, new; seen', 'zone-material(East Hills (5), Wolf Pelt) is 10: certain, new; seen',
        'zone-material(East Hills (5), Wolf Fang) is 10: certain, new; seen', 'monster-technique(Thornback Wasp) is yes: likely, new; seen', 'vista(East Hills (5)) is yes: certain, new; seen',
    ];
    // [part, severity, wound, minutes until it mends after the action]
    const west = [
        { won: 2, foes: ['frenzy-boar', 'frenzy-boar'], dmg: 20, col: 37, xp: 800, loot: [['Boar Hide', 10]], vista: 'the Rim', learned: learnedWest, fat: 230, wear: 7,
          inj: [['right-hand', 1, null, 1800], ['right-hand', 1, 'bruise', 1800], ['left-arm', 1, null, 1800], ['torso', 1, null, 1800], ['left-leg', 1, null, 1800]] },
        { won: 2, foes: ['frenzy-boar', 'frenzy-boar'], dmg: 0, col: 41, xp: 400, loot: [['Boar Hide', 20]], vista: null, learned: [], fat: 230, wear: 4, inj: [['right-leg', 1, null, 1800]] },
        { won: 2, foes: ['dire-wolf', 'frenzy-boar'], dmg: 19, col: 76, xp: 0, loot: [['Boar Hide', 10]], vista: null, learned: ['monster-technique(Dire Wolf) is yes: doubtful, new; seen'], fat: 230, wear: 6, inj: [] },
        { won: 2, foes: ['frenzy-boar', 'frenzy-boar'], dmg: 0, col: 43, xp: 0, loot: [['Boar Hide', 10]], vista: null, learned: [], fat: 230, wear: 3, inj: [] },
        { won: 2, foes: ['frenzy-boar', 'frenzy-boar'], dmg: 5, col: 48, xp: 0, loot: [['Boar Hide', 20]], vista: null, learned: [], fat: 230, wear: 5, inj: [] },
    ];
    const east = [
        { won: 2, foes: ['hill-wolf', 'thornback-wasp'], dmg: 96, col: 255, xp: 1200, loot: [['Wolf Fang', 10]], vista: 'the Beacon Stone', learned: learnedEast, fat: 230, wear: 9,
          inj: [['left-leg', 1, null, 1800], ['left-leg', 1, 'cut', 129], ['right-arm', 1, null, 1800], ['torso', 1, null, 1800], ['right-leg', 1, null, 1800], ['left-arm', 1, null, 1800], ['left-arm', 1, 'cut', 129]] },
        { won: 2, foes: ['hill-wolf', 'thornback-wasp'], dmg: 67, col: 369, xp: 800, loot: [['Wolf Pelt', 10], ['Wolf Fang', 10], ['Wasp Chitin', 10]], vista: null, learned: [], fat: 230, wear: 6, inj: [['left-leg', 1, 'cut', 129], ['left-arm', 1, 'cut', 129]] },
        { won: 2, foes: ['thornback-wasp', 'thornback-wasp'], dmg: 48, col: 333, xp: 400, loot: [['Wasp Chitin', 20]], vista: null, learned: [], fat: 278, wear: 7, inj: [['left-arm', 1, 'cut', 129], ['head', 1, null, 1800]] },
        { won: 2, foes: ['thornback-wasp', 'thornback-wasp'], dmg: 52, col: 430, xp: 0, loot: [['Wasp Chitin', 10]], vista: null, learned: [], fat: 255, wear: 6, inj: [['left-arm', 1, 'cut', 129]] },
        { won: 2, foes: ['thornback-wasp', 'thornback-wasp'], dmg: 52, col: 390, xp: 0, loot: [], vista: null, learned: [], fat: 255, wear: 7, inj: [['left-arm', 1, 'cut', 129]] },
    ];
    [west, east].forEach((rows) => rows.forEach((r) => { r.minutes = 120; }));

    G.data.world = {
        explore: { 1: west, 5: east },
        // The rule of the stalled ending, in days after the floor opened.
        stalledAfterDays: 120,
        // A death as the realm keeps it: the public record of another life, shown after a person's own end.
        record: {
            name: 'Agil', id: 0, day: 26, clock: '11:10', foe: 'windwasp', foeName: 'Windwasp', place: 'Windcut Shelf', rounds: 41,
            tag: 'Fatal battle · Windwasp ×2 · Defeated', alone: 'Agil alone · none came back', came: '09:10', why: 'to explore the frontier, because taking up searching would cost them little',
            mourned: 9, wakes: 3, leftTo: 'Shun Inoue', left: 'their place in The Lamplighters’ Hall',
            carried: ['Rye Field Bind II', 'Sting Salve II'], carriedIcons: { 'Rye Field Bind II': 'rye-field-bind', 'Sting Salve II': 'sting-salve' },
            mourners: ['Shun Inoue', 'Keiko Mori', 'Keiko Watanabe'], life: 'Medic to scout. Days 3 to 20: broke their word five times. Day 9: let down by Shun Inoue, whom they had made a friend.',
        },
        // The first floor's end in the reference run, as the history page tells it.
        floorCleared: {
            boss: 'Illfang the Kobold Lord', power: 600, place: 'Illfang’s Chamber', day: 25, march: 'fifth', caller: 'Jiro Abe', with: ['Ducker', 'Yuki Watanabe'], fallen: ['Ducker'], lastBlow: 'Yuki Watanabe',
            drop: 'Coat of Midnight', dropIcon: 'coat-of-midnight', dropTo: 'Yuki Watanabe',
        },
    };
})();
