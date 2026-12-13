{
  description = "tauri-desktop-app — Rust × Tauri desktop-app wannier cell";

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
        description = "tauri-desktop-app — Rust × Tauri desktop-app wannier cell";
        format = "wannier-cell/1";
        framework = "tauri";
        language = "rust";
        license = "Apache-2.0";
        name = "tauri-desktop-app";
        path = "cells/rust/templates/tauri/desktop-app";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "desktop-app";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "tauri-desktop-app-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
