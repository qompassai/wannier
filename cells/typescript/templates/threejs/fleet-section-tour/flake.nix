{
  description = "fleet-section-tour — TypeScript × Three.js section-tour template";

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
        description = "fleet-section-tour — TypeScript × Three.js section-tour template";
        format = "wannier-cell/1";
        framework = "threejs";
        language = "typescript";
        license = "Apache-2.0";
        name = "fleet-section-tour";
        path = "cells/typescript/templates/threejs/fleet-section-tour";
        # Pre-registration revision: the base commit this cell was built
        # on (b45b348). Registration replaces this with the landing
        # commit in a separate act.
        revision = "b45b34872bbe1af6f6269ac915ffca5701329ab9";
        source = "estate-authored";
        useCase = "fleet-section-tour";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "fleet-section-tour-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
