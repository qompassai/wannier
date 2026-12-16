{
  description = "js-pyscript — JS × PyScript template-bridge wannier cell";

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
        description = "js-pyscript — JS × PyScript template-bridge wannier cell";
        format = "wannier-cell/1";
        framework = "pyscript";
        language = "js";
        license = "Apache-2.0";
        name = "js-pyscript";
        path = "cells/js/templates/frameworks/pyscript";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "python-in-browser";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "js-pyscript-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
