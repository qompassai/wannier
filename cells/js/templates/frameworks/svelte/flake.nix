{
  description = "js-svelte — JavaScript × Svelte web-frontend wannier cell";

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
        description = "js-svelte — JavaScript × Svelte web-frontend wannier cell";
        format = "wannier-cell/1";
        framework = "svelte";
        language = "js";
        license = "Apache-2.0";
        name = "js-svelte";
        path = "cells/js/templates/frameworks/svelte";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "web-frontend";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "js-svelte-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
