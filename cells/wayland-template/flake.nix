{
  description = "wayland-template — folded template cell";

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
        description = "wayland-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "wayland";
        license = "Apache-2.0";
        name = "wayland-template";
        path = "cells/wayland-template";
        revision = "dbf0843bfde1b551a5d5937851b63b33b5b53180";
        source = "qompassai/wayland-template@df457c5f736e38900bc5edf9bcbfaad8bc978575";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "wayland-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
