{
  description = "wasm — folded language cell";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in
    {
      metadata = {
        copyrightHolder = "Qompass AI";
        description = "wasm — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "wasm";
        license = "Apache-2.0";
        name = "wasm";
        path = "cells/wasm";
        revision = "bd83026ce0bdf894eb8edfd3016a30b095685d54";
        source = "qompassai/wasm@7c950fda7c3c34b59a640f238397a8d8d9d5eda4";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "wasm-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
