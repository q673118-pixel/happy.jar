# Happy — Crawler asset audit

Runtime model, texture and animation resources were replaced from the repository-root Crawler archive. The source archive and obsolete root-level animation drafts are removed after successful validation.

## Imported asset validation

- Geometry entries: 1
- Named geometry bones: 43
- Geometry cubes: 125
- Animation clips: 27
- Texture dimensions: 512 × 512
- Every animation bone channel resolves to a bone in the imported geometry.
- PNG signature and both JSON documents validated before replacement.

## Runtime checks still required

- Check UV mapping and texture alignment in-game.
- Check model scale, render bounds and collision-box alignment.
- Check Steve idle/walk, both transformations, crawler idle/walk/run and death clips in-game.
