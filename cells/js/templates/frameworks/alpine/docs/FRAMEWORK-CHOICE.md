# Framework choice - Alpine.js 3.17.6

## Version and licence evidence

- **Framework:** Alpine.js, version **3.17.6**, licence **MIT**.
- **Source of evidence:** the npm registry record for
  `alpinejs@3.17.6` (`npm view alpinejs@3.17.6 version license`),
  coordinator-verified against npm on 2026-12-15; the vendored
  artefact's own header carries the same MIT licence line.

## Vendoring decision

Alpine is a no-build framework: its own documented usage is a single
`<script defer>` tag. This cell therefore vendors the artefact
instead of taking a runtime dependency:

- Obtained with `npm pack alpinejs@3.17.6`; the package's
  `dist/cdn.min.js` is copied verbatim to
  `template/assets/alpine.min.js` (55969 bytes).
- **sha256 of the vendored artefact:** `ec12bbfe1107631b4947819a300ba3a10d648ce440902b66e791f97c044c23fe`
- `template/index.html` loads it with `defer`, per Alpine's own
  instruction. Swapping the artefact means re-recording this hash.

## Build / serve shape

- **Build:** none, by design. There is no bundler and no `build`
  script; the gate battery records the absence rather than skipping
  it silently.
- **Serve:** the page and its assets are static files served as one
  unit by the same Python stack that renders the page (see
  `docs/PAIRING.md`).
- **package.json exists for gate tooling only** - vitest `5.1.2`,
  jsdom `31.3.0`, @biomejs/biome `2.6.11`, all exact pins, all
  devDependencies. The shipped `pnpm-lock.yaml` covers that dev
  tooling only and records no runtime dependency.

## Deviations from the estate JS standard

- **Plain JS by nature:** the cell ships no TypeScript sources -
  Alpine components are expressions in HTML attributes, and the
  example's own script surface is the test file. TS posture: the
  estate `tsconfig.json` still ships in the payload (`strict`,
  `noUncheckedIndexedAccess`, `noImplicitOverride`,
  `moduleResolution: "bundler"`, `allowJs` on, `checkJs` off) and
  scip-typescript indexes the render's JS sources under it; any
  future buildable addition to the cell is TypeScript-first per the
  standard.
- **No bundler-mandated variants:** `module: "ESNext"` /
  `moduleResolution: "bundler"` are kept as the standard states;
  nothing in the cell consumes them at runtime.
- **Lint scope:** `pnpm lint` is `biome check .` over the cell's own
  sources; the vendored minified artefact
  (`assets/alpine.min.js`) and wannier's generated
  `.wannier-answers.yml` render metadata are excluded by name in
  `biome.json` - linting a third-party minified build would test the
  minifier, not the cell.
