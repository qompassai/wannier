# vulkan-game-env — SFW game/animation Vulkan environment (derived cell)

Derived from [qompassai/Vulkan](https://github.com/qompassai/Vulkan) at HEAD `d35dc7d420445f3eb703378fc4cb136db952d23f` on 2026-12-01 (fold provenance in `wannier.yml`). Every file under `template/` is byte-identical to the same path in the source repo; nothing was edited.

What it is for: a complete XDG Vulkan environment for developing and running SFW Vulkan games and animation tools — loader configuration, ICD manifests, explicit/implicit layer manifests, device profiles (LunarG desktop baseline, KHR roadmap, Android baselines/minimums for desktop and phone targets), vkconfig preset configurations, and the SDK quickstart installer (`scripts/quickstart.sh`, which parameterizes itself through the standard XDG environment variables at run time).

Subset rule: `.config/vulkan/**` plus `.config/vk_layer_settings.txt` and `scripts/quickstart.sh`, with two exclusions:

- `.config/vulkan/registry/` — the vendored Khronos Vulkan registry (vk.xml, validusage, generator tooling): specification material, not project environment; preserved in the verbatim `vulkan` cell.
- `.config/vulkan/lunarg-vkconfig/vkconfig.jsonc` — vkconfig's persisted UI state carrying one machine's local paths (`/home/phaedrus/VulkanSDK`); vkconfig regenerates it. The preset configurations under `lunarg-vkconfig/configurations/` are carried.

Parameters: none (`questions: {}` in `wannier.yml`) — the carried files install verbatim; host-specific values are the Vulkan loader's own (system layer/ICD paths) or the quickstart's XDG variables.

Reference census: no file in this cell references a source-repo path the cell does not carry (mechanical census; see the fold record in `docs/FOLD-RECORD.md`). Absolute paths in the manifests are Vulkan loader paths resolved on the target host.
