# intel-openvino — OpenVINO worked examples (derived cell)

Derived from [qompassai/intel](https://github.com/qompassai/intel) at HEAD `a359a2866218520f95b77ce640b15d6667912711` on 2026-12-03 (fold provenance in `wannier.yml`). Every file under `template/` is byte-identical to the same path in the source repo; nothing was edited.

What it is for: the source repo's OpenVINO example set — three notebook tracks adapted from the upstream OpenVINO notebooks: `openvino/hf/` (Hugging Face Transformers to OpenVINO IR conversion, via torch and via Optimum Intel), `openvino/mcp/` (an MCP agent built on Qwen-Agent with the LLM served through OpenVINO; `llm_config.py` and `gradio_helper.py` are the track's own code), and `openvino/imagegen/` (Flex.2 text-to-image generation with universal control through OpenVINO; `gradio_helper.py` and `ov_flex2_helper.py` are the track's own code).

Subset rule: `openvino/**` complete (8 files). Exclusions: the environment bootstrap (carried as `cells/intel-oneapi`) and the repo furniture and profile content (preserved in the verbatim `intel` cell only).

Parameters: none (`questions: {}` in `wannier.yml`) — the carried files install verbatim.

Reference census: one carried file references a path outside this cell — `openvino/imagegen/README.md` links `../../README.md` (the source repo's root README, its installation guide), which is not carried here; it is preserved in the verbatim `intel` cell. The notebooks also import `notebook_utils` and `cmd_helper`, which are fetched from the upstream openvino_notebooks repository at run time, as in the source.
