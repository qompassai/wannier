{
  description = "uniffi-bindings — Rust × UniFFI bindings wannier cell";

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
        description = "uniffi-bindings — Rust × UniFFI bindings wannier cell";
        format = "wannier-cell/1";
        framework = "uniffi";
        language = "rust";
        license = "Apache-2.0";
        name = "uniffi-bindings";
        path = "cells/rust/templates/uniffi/bindings";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "bindings";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "uniffi-bindings-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
