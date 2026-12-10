{
  description = "valkey-template — folded template cell";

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
        description = "valkey-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "valkey";
        license = "Apache-2.0";
        name = "valkey-template";
        path = "cells/valkey-template";
        revision = "d48874ec0720e6f8f2354c2df77041000d91ab75";
        source = "qompassai/valkey-template@671f4bc99356058bfdc84ea9072e0bffa4b750a2";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "valkey-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
