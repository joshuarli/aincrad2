# Asset provenance

- `src/textures.ts` draws every tile, the placeholder avatar and all labels procedurally with the
  Canvas 2D API. No external art, map, font or sprite sheet is copied or bundled.
- The serif stack names fonts already installed by the operating system. No font file is shipped.
- [Phaser](https://phaser.io/) 3.90.0 is used under the MIT License. Its license text is distributed
  with the npm package under `node_modules/phaser/LICENSE.md`.
- The scene catalog is generated from an immutable aincrad2 release; it is not an artistic asset.
