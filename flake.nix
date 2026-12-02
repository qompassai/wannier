# wannier — SFW template registry MCP server (boudoir's twin) — reproducible dev environment via Nix flake.
#
# BLOCKED (package build): crane's source filter parses every Cargo.toml under src (cleanCargoTomlFilter/fromTOML); this repo ships Jinja template manifests under cells/*/template/ whose `members =` is blank until rendered - invalid TOML at scan time, by design. A package build needs a repo-side rename of the template manifests (e.g. Cargo.toml.jinja); that is a source change outside this rollout's file scope. DevShell lands now.
# What this flake does provide today: a pinned devShell with the
# toolchain and native inputs the build needs, and a flake check that
# builds that shell. `nix flake check` is the gate; cargo on the host
# remains the build path until the blocker clears.
#
# Estate pins: nixpkgs pinned to the same revision across the estate
# (proven by phlow's flake.lock, 2026-12-02).
{
  description = "wannier — SFW template registry MCP server (boudoir's twin)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};

      devShell = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [
          pkg-config
          cargo
          rustc
          rustfmt
          clippy
        ];
        buildInputs = with pkgs; [ ];
      };
    in
    {
      devShells.${system}.default = devShell;

      checks.${system}.devShell = devShell;
    };
}
