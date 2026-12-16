{
  description = "js-sveltekit — JavaScript × SvelteKit full-stack wannier cell";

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
        description = "js-sveltekit — JavaScript × SvelteKit full-stack wannier cell";
        format = "wannier-cell/1";
        framework = "sveltekit";
        language = "js";
        license = "Apache-2.0";
        name = "js-sveltekit";
        path = "cells/js/templates/frameworks/sveltekit";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "full-stack-web";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "js-sveltekit-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
