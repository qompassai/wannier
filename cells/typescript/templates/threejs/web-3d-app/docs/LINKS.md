# Links — Three.js

Official sources first. Currency evidence checked against primary
sources on **2026-12-09**.

## Official

- Documentation: https://threejs.org/docs/
- Manual (getting started, fundamentals): https://threejs.org/manual/
- Examples: https://threejs.org/examples/
- Reference / API: https://threejs.org/docs/#api/en/core/Scene
- Repository: https://github.com/mrdoob/three.js
- Changelog / releases: https://github.com/mrdoob/three.js/releases
- npm package: https://www.npmjs.com/package/three
- Community / support: https://discourse.threejs.org/

## Currency evidence (2026-12-09)

- Latest release: **r187** (`three` 0.187.0 on npm), published
  2026-10-30 — GitHub releases page and the npm registry agree
  (both queried 2026-12-09).
- Default-branch activity: commits on 2026-12-09 itself
  (e.g. `9bf6d406a1`, 2026-12-09T16:14:15Z) — repository API.
- Death flags: none — repository is not archived, no deprecation or
  EOL notice in the repo or docs (checked 2026-12-09).
- Governance: stewarded by Ricardo Cabello (mrdoob) with an active
  maintainer/contributor community on GitHub —
  https://github.com/mrdoob/three.js/graphs/contributors

## Asset pipeline tooling

- glTF Transform (CLI + SDK): https://gltf-transform.dev/ —
  `inspect` / `validate` / `optimize` and the scripted pipeline
  of `docs/ASSET-PIPELINE.md`. CLI verified at 4.5.1 on
  2026-12-09.
- KTX-Software (the `ktx` tool the KTX2 commands shell out to):
  https://github.com/KhronosGroup/KTX-Software

## Adapted sources (attribution)

- CloudAI-X, *threejs-skills* — the `threejs-asset-pipeline`
  and `threejs-performance` skills were adapted (re-derived
  against three 0.187.0, no text reproduced) into
  `docs/ASSET-PIPELINE.md` and `docs/PERFORMANCE.md` on
  2026-12-09. Repository: https://github.com/CloudAI-X/threejs-skills
  — MIT License, Copyright (c) 2026 CloudAI-X (LICENSE file at
  the repository root, verified firsthand at intake 2026-12-09).
