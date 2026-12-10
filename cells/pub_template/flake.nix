{
  description = "pub_template — folded template cell";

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
        description = "pub_template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "pub_template";
        license = "Apache-2.0";
        name = "pub_template";
        path = "cells/pub_template";
        revision = "10a0377f3911fa205474f2e156b5001c1d252edd";
        source = "qompassai/pub_template@762ab4a982682e133ebbef5a05c5006a4e267310";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "pub_template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
