{
  description = "salesforce-template — folded template cell";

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
        description = "salesforce-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "salesforce";
        license = "Apache-2.0";
        name = "salesforce-template";
        path = "cells/salesforce-template";
        revision = "4ffdaef2cc00955bb4150fb4c31e12c47d0e97c8";
        source = "qompassai/salesforce-template@ed7e22f8d5fff69fb0be55c203fd7f201ae8cb8f";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "salesforce-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
