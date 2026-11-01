# Asset provenance

- `src/textures.ts` draws every tile, roof, tree, bush, flower, stall, sign, window, avatar,
  portrait and label frame procedurally with the Canvas 2D API. The art is original in-repo work,
  not a copied or downloaded sprite sheet; there is no external map or texture atlas.
- The serif stack names fonts already installed by the operating system. No font file is shipped.
- [Phaser](https://phaser.io/) 3.90.0 is used under the MIT License. Its license text is distributed
  with the npm package under `node_modules/phaser/LICENSE.md`.
- The scene catalog is generated from an immutable aincrad2 release; it is not an artistic asset.
- The only bundled third-party code is Phaser and its transitive npm dependencies, recorded in
  `package-lock.json`.
