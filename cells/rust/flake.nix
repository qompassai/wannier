{
  description = "Rust — folded language cell";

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
        description = "Rust — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "rust";
        license = "Apache-2.0";
        name = "rust";
        path = "cells/rust";
        revision = "cc14c4569f697009f14d1a07c8295f3363432a10";
        source = "qompassai/Rust@332c1ee5dac9a09bd8c8dc4ed3a1470af8f62798";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "rust-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
