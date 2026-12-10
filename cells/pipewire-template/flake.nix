{
  description = "pipewire-template — folded template cell";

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
        description = "pipewire-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "pipewire";
        license = "Apache-2.0";
        name = "pipewire-template";
        path = "cells/pipewire-template";
        revision = "13763e7e485480d0f395c9bdbfac2fbaf4207891";
        source = "qompassai/pipewire-template@736be5712a6d72f483b888ad8e6d96d017d88759";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "pipewire-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
