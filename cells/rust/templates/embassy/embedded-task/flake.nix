{
  description = "embassy-embedded-task — Rust × Embassy embedded-task wannier cell";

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
        description = "embassy-embedded-task — Rust × Embassy embedded-task wannier cell";
        format = "wannier-cell/1";
        framework = "embassy";
        language = "rust";
        license = "Apache-2.0";
        name = "embassy-embedded-task";
        path = "cells/rust/templates/embassy/embedded-task";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "embedded-task";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "embassy-embedded-task-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
