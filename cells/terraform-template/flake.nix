{
  description = "terraform-template — folded template cell";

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
        description = "terraform-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "terraform";
        license = "Apache-2.0";
        name = "terraform-template";
        path = "cells/terraform-template";
        revision = "77e1e84605f3d92d49662e6c060b47aa28c6d682";
        source = "qompassai/terraform-template@c7898f65ffe8cbc33678a7adda2dede62d6ad970";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "terraform-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
