{
  description = "gtk-template — folded template cell";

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
        description = "gtk-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "gtk";
        license = "Apache-2.0";
        name = "gtk-template";
        path = "cells/gtk-template";
        revision = "18cbc4b1f21527fe0cc47a27e7075c5c350ad254";
        source = "qompassai/gtk-template@b86edb66066c84bb6bdb6e2ae7533dec7d548b51";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "gtk-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
