{
  description = "desktop-app — Rust × Slint framework template";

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
        description = "desktop-app — Rust × Slint framework template";
        format = "wannier-cell/1";
        framework = "slint";
        language = "rust";
        license = "Apache-2.0";
        name = "desktop-app";
        path = "cells/rust/templates/slint/desktop-app";
        revision = "c66e08a5970e684ed7d43f91c2b5f71c915d06bb";
        source = "estate-authored";
        useCase = "desktop-app";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "desktop-app-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
