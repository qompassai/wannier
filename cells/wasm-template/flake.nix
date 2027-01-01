{
  description = "wasm-template — folded template cell";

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
        description = "wasm-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "wasm";
        license = "Apache-2.0";
        name = "wasm-template";
        path = "cells/wasm-template";
        revision = "f57c6ae93ac8101cfd57a932ef22d5d6ff27e8c0";
        source = "qompassai/wasm-template@7fdf861807ac04f3770b71e05c16f1b4a61be5dc";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "wasm-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
