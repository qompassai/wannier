{
  description = "language-template — folded template cell";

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
        description = "language-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "language";
        license = "Apache-2.0";
        name = "language-template";
        path = "cells/language-template";
        revision = "7cdfdb3ab94ab7839d0c2e4a5dc27f5d2ec502a0";
        source = "qompassai/language-template@2606a551b4dee9ec2e1294715ef0238b73e89bf8";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "language-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
