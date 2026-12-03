# intel-oneapi — Intel oneAPI/OpenVINO environment (derived cell)

Derived from [qompassai/intel](https://github.com/qompassai/intel) at HEAD `a359a2866218520f95b77ce640b15d6667912711` on 2026-12-03 (fold provenance in `wannier.yml`). Every file under `template/` is byte-identical to the same path in the source repo; nothing was edited.

What it is for: bootstrapping the Intel oneAPI + OpenVINO stack on a fresh machine — a Nix flake (`flake.nix`) that assembles the oneAPI components (oneDNN, OpenVINO, oneTBB, oneMKL, OpenImageDenoise, ISA-L, libVPL, MediaSDK, OpenPGL, intel/llvm and the Intel GPU driver sources), the equivalent portable shell installer (`scripts/quickstart.sh`, which parameterizes itself through `ONEAPI_ROOT` and the `XDG_*` variables at run time), and the direnv hook (`.envrc`, `use flake`) that activates the flake.

Subset rule: `flake.nix`, `.envrc`, `scripts/quickstart.sh` — the complete environment-bootstrap surface of the source repo. Everything else (the OpenVINO examples, the profile README, the citation furniture, the `.ai/memory` files) is excluded here and preserved in the verbatim `intel` cell; the examples are carried separately as `cells/intel-openvino`.

Parameters: none (`questions: {}` in `wannier.yml`) — the carried files install verbatim; host values are the installer's own environment variables.

Reference census: no file in this cell references a source-repo path the cell does not carry (mechanical census; see the fold record in `docs/FOLD-RECORD.md`). The flake and the installer fetch upstream Intel sources over the network at run time; those are network inputs, not repo paths.
