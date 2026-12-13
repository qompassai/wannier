{
  description = "rtic-embedded-task — Rust × RTIC embedded-task wannier cell";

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
        copyrightHolder = "Nice Thoughts Ranch";
        description = "rtic-embedded-task — Rust × RTIC embedded-task wannier cell";
        format = "wannier-cell/1";
        framework = "rtic";
        language = "rust";
        license = "Apache-2.0";
        name = "rtic-embedded-task";
        path = "cells/rust/templates/rtic/embedded-task";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "embedded-task";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "rtic-embedded-task-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
