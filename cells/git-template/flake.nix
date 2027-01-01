{
  description = "git-template — folded template cell";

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
        description = "git-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "git";
        license = "Apache-2.0";
        name = "git-template";
        path = "cells/git-template";
        revision = "e04ca905c74d866fe389aa21ca2357ef85f93104";
        source = "qompassai/git-template@7f772f44c4533af5ee0b919a67601ac049dda919";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "git-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
