{
  description = "slint-android-app — Rust × Slint android-app wannier cell";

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
        description = "slint-android-app — Rust × Slint android-app wannier cell";
        format = "wannier-cell/1";
        framework = "slint";
        language = "rust";
        license = "Apache-2.0";
        name = "slint-android-app";
        path = "cells/rust/templates/slint/android-app";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "android-app";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "slint-android-app-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
