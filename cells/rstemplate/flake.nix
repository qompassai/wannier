{
  description = "rstemplate — folded template cell";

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
        description = "rstemplate — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "rstemplate";
        license = "Apache-2.0";
        name = "rstemplate";
        path = "cells/rstemplate";
        revision = "c97db4e45b2f35121b265d87189a1aa28c59eada";
        source = "qompassai/rstemplate@8627a74b0ef4f45b37c7d8de0d1df1062bb114a0";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "rstemplate-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
