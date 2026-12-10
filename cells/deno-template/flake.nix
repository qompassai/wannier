{
  description = "deno-template — folded template cell";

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
        description = "deno-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "deno";
        license = "Apache-2.0";
        name = "deno-template";
        path = "cells/deno-template";
        revision = "e339e5fbfcf5b40544daae0be73d38d674ea1118";
        source = "qompassai/deno-template@c3025a126208a3a0cb3e435960015a663f12fa0d";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "deno-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
