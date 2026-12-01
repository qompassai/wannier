# vulkan-vkconfig — vkconfig presets for Vulkan game/animation development (derived cell)

Derived from [qompassai/Vulkan](https://github.com/qompassai/Vulkan) at HEAD `d35dc7d420445f3eb703378fc4cb136db952d23f` on 2026-12-01 (fold provenance in `wannier.yml`). Every file under `template/` is byte-identical to the same path in the source repo; nothing was edited.

What it is for: the LunarG vkconfig preset configurations used when developing, debugging, and capturing Vulkan game/animation work — Validation, Synchronization, Frame Capture, API dump, Crash Diagnostic, Loader Messages, Portability, Disable All Vulkan Layers — plus the loader settings document (`vulkan/loader_settings.d/vk_loader_settings.json`).

Subset rule: `vulkan/lunarg-vkconfig/configurations/**` plus `vulkan/loader_settings.d/vk_loader_settings.json`. Excluded: `vulkan/lunarg-vkconfig/vkconfig.json` — vkconfig's persisted UI state carrying one machine's local paths (`/home/phaedrus/VulkanSDK`); vkconfig regenerates it.

Parameters: none (`questions: {}` in `wannier.yml`). The presets name layer manifests that the Vulkan loader resolves on the host (SDK/system layer directories) at run time; no file in this cell references a source-repo path the cell does not carry (mechanical census; see the fold record in `docs/FOLD-RECORD.md`).
