{
  description = "Zig — folded language cell";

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
        description = "Zig — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "zig";
        license = "Apache-2.0";
        name = "zig";
        path = "cells/zig";
        revision = "49f4ecb4aad0bb72d123556cf08b47c80d881479";
        source = "qompassai/Zig@35ea7451969a759fd808a586cea87e6fc3e9018c";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "zig-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
