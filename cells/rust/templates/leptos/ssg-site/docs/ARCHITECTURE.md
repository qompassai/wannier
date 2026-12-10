# Architecture — rendered ssg-site project

```mermaid
flowchart TD
    subgraph build["Build (cargo-leptos, release)"]
        CL[cargo-leptos =0.3.11<br/>reads package.metadata.leptos]
        SRV[server binary<br/>profile.release — speed<br/>axum + SSR]
        WASM[WASM library<br/>profile.wasm-release — size<br/>islands only]
        CL --> SRV
        CL --> WASM
    end
    subgraph payload["Payload sources"]
        PAGES[src/pages/*<br/>server components]
        ISL[src/islands.rs<br/>#island components]
        APP[src/app.rs<br/>shell: HydrationScripts islands=true<br/>+ Router]
        ROUTES[src/routes.rs<br/>ROUTES + WASM_BUDGET_BYTES]
    end
    PAGES --> SRV
    APP --> SRV
    ISL --> SRV
    ISL --> WASM
    subgraph pre["Prerender (scripts/prerender.sh)"]
        RUN[run server on 127.0.0.1:3000]
        SCRAPE[curl each route in ROUTES]
        DIST[dist/<br/>static HTML + pkg/ assets]
        RUN --> SCRAPE --> DIST
    end
    SRV --> RUN
    WASM -->|copied via target/site| DIST
    BUDGET[scripts/check-wasm-budget.sh<br/>raw WASM ≤ 250,000 B] -.->|gate| DIST
    subgraph visit["Visit (browser)"]
        HTML[prerendered HTML<br/>island markup already present]
        HYD[hydrate_islands<br/>only island code executes]
        HTML --> HYD
    end
    DIST --> HTML
```

## Notes

- **Ownership:** content owns nothing at runtime — pages are
  functions rendered once at prerender time. The only state in the
  system lives inside islands (here, the counter's `RwSignal`),
  and it is born in the browser.
- **The split that matters:** `src/pages/` and `src/app.rs` are
  compiled for the server; `src/islands.rs` is compiled for both
  (SSR renders its initial HTML, WASM hydrates it). Moving a
  component from `pages/` to `islands.rs` is the exact moment its
  cost starts being paid by every visitor — that is why the
  budget gate exists.
- **Data flow:** there is no runtime data flow to diagram beyond
  the island's own signal: request → prerendered file → island
  hydration. Sites that outgrow this (live data, sessions) have
  outgrown the cell — see the decision tree in the cell README.
- **Build flow:** cargo-leptos builds the server binary under
  `[profile.release]` and the WASM library under
  `[profile.wasm-release]` (`lib-profile-release` in the leptos
  metadata). The prerender script then treats the server as a
  scraper target and freezes its route list into `dist/`.
- **Security flow:** the CSP in `src/main.rs` pins the hydration
  bootstrap by hash; the deployed edge serves the same policy
  over `dist/`. A Leptos upgrade that changes the bootstrap
  bodies must re-pin the hashes in the same commit.
