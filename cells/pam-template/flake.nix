{
  description = "pam-template — folded template cell";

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
        description = "pam-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "pam";
        license = "Apache-2.0";
        name = "pam-template";
        path = "cells/pam-template";
        revision = "66c443db74d955a6a4ed9d7e4790ea0c4fc4658c";
        source = "qompassai/pam-template@f9f77a0a9cbc58a0103a6ae336455c551c176856";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "pam-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
