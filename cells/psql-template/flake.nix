{
  description = "psql-template — folded template cell";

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
        description = "psql-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "psql";
        license = "Apache-2.0";
        name = "psql-template";
        path = "cells/psql-template";
        revision = "2858d64e9890f7499c64eace77e124a471b89cb8";
        source = "qompassai/psql-template@d660ee464a65cbfbd90be139c6feb95ef74df8e8";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "psql-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
