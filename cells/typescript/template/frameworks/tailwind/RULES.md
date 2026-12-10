# Tailwind CSS v4 — design-system rules (docs pack)

Docs pack for the tailwind framework entry (see `README.md`
beside this file). Format: the adopted rule format
(TEMPLATE-STANDARD §6) — one rule per entry, individually
referenceable by id, each carrying a severity. Severities:
**critical** (breaks the v4 model or the token system),
**high** (silently produces wrong or unmaintainable output),
**medium** (drift and inconsistency over time), **low**
(convention; keeps packs and projects uniform).

Provenance: re-derived 2026-12-09 from the Tailwind CSS v4
mechanisms as documented at https://tailwindcss.com/docs and
from the evaluated Tailwind Design System v4 skill
(external-skills evaluation §1.5, item A7). That skill stated
no licence; no text is copied from it. When a tailwind cell is
built, these rules seed its docs pack and each rule's example
becomes a gate-checked artefact of that cell (CELL-SHAPE §5.3
analogue for CSS: the example must compile under the pinned
Tailwind version).

## Configuration

### TW-01 — Configure in CSS, not in a JavaScript config file
- **Severity:** critical
- **Rule:** A v4 project declares its configuration in the
  stylesheet that imports Tailwind: `@theme` for tokens,
  `@custom-variant` for variants, `@utility` for custom
  utilities. `tailwind.config.ts` is a v3 artefact; in v4 it
  is loaded only through the explicit legacy `@config`
  directive, which a new project does not use.
- **Why:** The CSS file is what the v4 compiler reads. A JS
  config sitting beside it is inert unless wired in, so the
  two sources disagree silently and the inert one wins every
  argument in review while losing every build.
- **Shape:**
  ```css
  @import "tailwindcss";

  @theme {
    /* tokens live here — see TW-04 */
  }
  ```

### TW-02 — One import entry point
- **Severity:** high
- **Rule:** The project's Tailwind entry is a single CSS file
  whose first statement is `@import "tailwindcss";`. Theme,
  variants, base-layer adjustments, and custom utilities are
  declared in that file or in files it imports — never in a
  second, parallel Tailwind import elsewhere in the project.
- **Why:** Two entry points produce two independently compiled
  utility sets; which one a given page gets becomes a bundler
  accident.

### TW-03 — Let source detection see the markup; declare strays with `@source`
- **Severity:** high
- **Rule:** Rely on v4's automatic content detection for files
  in the project tree; add an explicit `@source` only for
  class-bearing files outside it (a shared package, a
  generated template directory), and `@source not` for files
  inside the tree that must not be scanned.
- **Why:** A utility that is never generated fails silently —
  the class is present in markup and absent from the CSS, and
  nothing errors. Stray unscanned sources are the commonest
  cause.

## Design tokens

### TW-04 — Tokens are `@theme` variables, namespaced by kind
- **Severity:** critical
- **Rule:** Every design token is a CSS variable inside
  `@theme`, named in the namespace of the utility family it
  feeds: `--color-*` (colours), `--radius-*` (corner radii),
  `--animate-*` (animations), `--font-*`, `--text-*`,
  `--spacing` and the rest of the documented namespaces. A
  token outside `@theme` generates no utilities.
- **Shape:**
  ```css
  @theme {
    --color-surface: oklch(0.98 0.005 250);
    --radius-card: 0.75rem;
    --animate-rise: rise 0.4s ease-out;

    @keyframes rise {
      from { opacity: 0; transform: translateY(0.5rem); }
      to   { opacity: 1; transform: none; }
    }
  }
  ```
  Keyframes used by an `--animate-*` token are declared
  inside `@theme` with it, so they ship only when the
  animation utility is used.

### TW-05 — Three token levels: brand → semantic → component
- **Severity:** high
- **Rule:** Tokens are organised in three levels and
  references only point downward. **Brand** tokens hold raw
  values (the palette, the radius scale). **Semantic** tokens
  name a role (`--color-surface`, `--color-on-surface`,
  `--color-accent`) and take their value from a brand token.
  **Component** tokens name one component's slots and take
  their values from semantic tokens. Markup and component
  styles consume semantic and component tokens — never brand
  tokens directly.
- **Why:** A rebrand or a contrast fix then changes values at
  exactly one level. Markup that reaches past the semantic
  level hard-codes the palette into every page.

### TW-06 — Colour values in OKLCH
- **Severity:** medium
- **Rule:** Colour tokens are specified in OKLCH (the colour
  space of the v4 default palette), so lightness steps in a
  hand-built scale are perceptually even and opacity mixing
  via `color-mix` behaves predictably.
- **Why:** Equal numeric steps in RGB/HSL are not equal
  visual steps; a scale built there needs per-step eyeballing
  that OKLCH makes systematic.

### TW-07 — Dark mode is a semantic-token override behind one variant
- **Severity:** high
- **Rule:** Dark appearance is expressed by re-pointing the
  semantic tokens under the dark variant, not by sprinkling
  `dark:` utilities through markup. If the project drives
  dark mode from a class or attribute rather than the media
  query, that strategy is declared once, at the entry point:
  ```css
  @custom-variant dark (&:where(.dark, .dark *));
  ```
  and the semantic tokens are overridden under it.
- **Why:** v4's default `dark:` variant follows
  `prefers-color-scheme`; a class-driven project that never
  declares the variant has a dark mode that ignores its own
  toggle. Token-level override keeps the markup identical in
  both modes — `dark:` in markup is reserved for the rare
  genuinely modal difference.

### TW-08 — Radius and motion are tokens, not literals
- **Severity:** medium
- **Rule:** Corner radii come from the `--radius-*` scale and
  every animation from an `--animate-*` token. A literal
  `border-radius` or a hand-written `@keyframes` outside
  `@theme` in component CSS is a defect.
- **Why:** Literals bypass the scale, so the project's corners
  and motion drift one component at a time and no single edit
  re-tunes them.

## Components and utilities

### TW-09 — Component architecture: base → variants → sizes → states → overrides
- **Severity:** medium
- **Rule:** A component's classes are composed in a fixed
  order of concern: the base (layout and shared structure),
  then the variant (which semantic tokens it wears), then the
  size, then state styles (hover, focus-visible, disabled),
  then the caller's overrides, last. Each concern is a
  separate, nameable class group — in the component's own
  stylesheet layer or its framework component definition —
  not one undifferentiated class string.
- **Why:** A fixed order makes specificity fights structural
  rather than accidental: an override wins because it is the
  override layer, not because it happened to come later in a
  file.

### TW-10 — Custom utilities via `@utility`, not component classes that mimic them
- **Severity:** medium
- **Rule:** A reusable single-purpose pattern that should
  compose with variants (`hover:`, `dark:`) is declared with
  `@utility`. A plain CSS class cannot take variants; reaching
  for one where variant composition is needed produces
  hand-duplicated state styles.
- **Shape:**
  ```css
  @utility text-balance-headline {
    text-wrap: balance;
    letter-spacing: -0.01em;
  }
  ```

### TW-11 — Arbitrary values are an escape hatch, not a token route
- **Severity:** high
- **Rule:** A bracket value (`w-[17px]`, `bg-[#bada55]`) in
  markup is a one-off by definition. The second occurrence of
  the same arbitrary value promotes it: colours and radii to
  a token (TW-04/TW-05), repeated patterns to a `@utility`
  (TW-10).
- **Why:** Arbitrary values are invisible to the token system:
  they do not re-theme, do not appear in the scale, and a
  design change cannot find them except by searching markup
  for literals.

### TW-12 — No `@apply` chains as a styling system
- **Severity:** low
- **Rule:** `@apply` may assemble a small base style (a
  reset-like rule in the base layer); it is not used to build
  component classes out of long utility lists. Components are
  structured per TW-09.
- **Why:** Long `@apply` lists recreate the opaque class soup
  the utility model exists to avoid, and they hide which
  utilities a component actually depends on from source
  detection review.
