{
  description = "Plain-Python agent runtime (planner -> coder -> reviewer loop)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      supportedSystems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" ];
      forEachSupportedSystem = f:
        nixpkgs.lib.genAttrs supportedSystems (system:
          f { pkgs = import nixpkgs { inherit system; }; });
    in {
      devShells = forEachSupportedSystem ({ pkgs }: {
        default = pkgs.mkShell {
          # The flake is the environment of record: CPython 3.14
          # plus the exact dev tools pinned in pyproject.toml's
          # PEP 735 dev group (ruff, pytest). No venv, no pip
          # installs — enter the shell and run the gates.
          packages = with pkgs; [
            python314
            ruff
            python314Packages.pytest
            git
          ];
        };
      });
    };
}
