{
  description = "tauri-template — folded template cell";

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
        description = "tauri-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "tauri";
        license = "Apache-2.0";
        name = "tauri-template";
        path = "cells/tauri-template";
        revision = "b0c02cea570b3c5dfa37750d39f226f24c284243";
        source = "qompassai/tauri-template@0b16efad345a44d55ddc63fa33cae4347e4c1a5f";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "tauri-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
