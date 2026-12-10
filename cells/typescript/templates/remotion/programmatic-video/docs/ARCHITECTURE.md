# Architecture — the rendered project

How a project rendered from the `programmatic-video` cell is
put together, and how a frame travels from code to MP4.

```mermaid
flowchart TB
    subgraph project["Rendered project"]
        index["src/index.ts<br/>registerRoot()"]
        root["src/Root.tsx<br/>&lt;Composition&gt; registry"]
        comp["src/TitleCard.tsx<br/>pure function of frame"]
        config["remotion.config.ts<br/>render settings of record"]
        public["public/<br/>pinned assets via staticFile()"]
        index --> root --> comp
        comp -.->|staticFile| public
    end

    subgraph routes["Render routes (one composition model)"]
        studio["Studio<br/>npx remotion studio"]
        cli["CLI<br/>npx remotion render"]
        node["Node API<br/>bundle → selectComposition → renderMedia"]
        lambda["Lambda / Cloud Run<br/>chunked cloud rendering"]
    end

    root --> studio
    root --> cli
    root --> node
    root --> lambda
    config -.->|pins format| cli
    config -.->|pins format| node

    subgraph engine["Render engine"]
        tabs["Headless Chrome tabs<br/>evaluate component per frame"]
        capture["Frame capture<br/>PNG (config of record)"]
        encode["FFmpeg encode<br/>h264 · yuv420p"]
        tabs --> capture --> encode
    end

    cli --> engine
    node --> engine
    encode --> mp4["out/*.mp4"]
```

## Notes

- **`src/index.ts`** is the entry point every route consumes;
  it only calls `registerRoot()`. **`src/Root.tsx`** is the
  composition registry — id, dimensions, fps, duration live
  there (via the `TITLE_CARD` constants), nowhere else.
- **`src/TitleCard.tsx`** is the hello-surface composition
  and the model for all later ones: every visual value is
  derived from `useCurrentFrame()` and named constants. If a
  value cannot be recomputed from the frame number alone,
  it does not belong in a composition.
- **`remotion.config.ts`** carries the render settings of
  record (PNG frame capture, yuv420p, h264). CLI flags and
  `renderMedia()` options can override them per call — the
  cell's discipline is that they don't; a render must be
  reproducible from the repo alone.
- **Assets** enter only through `public/` + `staticFile()`
  or bundled imports: the project is webpack-bundled before
  rendering, and only bundled assets exist during the
  render. There is no filesystem access inside a composition.
- **Parallelism is the engine's business, not the code's.**
  Frames are evaluated in multiple headless-Chrome tabs in
  arbitrary order and encoded in parallel; that is exactly
  why the purity rules in `AGENTS.md` (seeded randomness,
  frame-only clock, delayRender for async) are load-bearing.
