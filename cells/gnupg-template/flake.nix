{
  description = "gnupg-template — folded template cell";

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
        description = "gnupg-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "gnupg";
        license = "Apache-2.0";
        name = "gnupg-template";
        path = "cells/gnupg-template";
        revision = "e32a8e6fa256522abb30a6468fbee2334ea04256";
        source = "qompassai/gnupg-template@6b5c9bab8e026fd604ae4fa1a88a53e70990c57b";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "gnupg-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
