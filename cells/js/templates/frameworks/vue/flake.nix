{
  description = "js-vue — JavaScript × Vue web-frontend wannier cell";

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
        description = "js-vue — JavaScript × Vue web-frontend wannier cell";
        format = "wannier-cell/1";
        framework = "vue";
        language = "js";
        license = "Apache-2.0";
        name = "js-vue";
        path = "cells/js/templates/frameworks/vue";
        revision = "0.1.0";
        source = "estate-authored";
        useCase = "web-frontend";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "js-vue-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
