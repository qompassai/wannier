{
  description = "obs-template — folded template cell";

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
        description = "obs-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "obs";
        license = "Apache-2.0";
        name = "obs-template";
        path = "cells/obs-template";
        revision = "c406772062b4e2c2e4e192ae726e20e405c73588";
        source = "qompassai/obs-template@cf7656d0fcdac6ef8ed34e377174bd0d1120a16e";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "obs-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
