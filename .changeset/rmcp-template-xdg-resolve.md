---
"wannier": patch
---

Wire xdg-resolve/1 into the rmcp mcp-app-repo template (item6b T5.4): the scaffold gains a rev-pinned git dependency on the xdg-resolve crate housed in gunsmith, a `paths` doctor verb in main (also printed to stderr at serve start), the xdg paths block in server.json, and the S5 sandbox probe as a template battery test (tests/xdg_probe.rs).
