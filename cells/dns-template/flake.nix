{
  description = "dns-template — folded template cell";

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
        description = "dns-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "dns";
        license = "Apache-2.0";
        name = "dns-template";
        path = "cells/dns-template";
        revision = "3770265530b4afad2832b05094714a957decb13d";
        source = "qompassai/dns-template@e953312db55afd8e74ccee25b9bced4642ab4779";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "dns-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
