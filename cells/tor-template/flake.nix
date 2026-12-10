{
  description = "tor-template — folded template cell";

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
        description = "tor-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "tor";
        license = "Apache-2.0";
        name = "tor-template";
        path = "cells/tor-template";
        revision = "d3d6d62d3f48026dc658449c6ef8b6e866a2fcbe";
        source = "qompassai/tor-template@b29cbd9db6298f4abcf0d03826fa5447ca1e02d5";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "tor-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
