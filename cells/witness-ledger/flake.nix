{
  description = "witness-ledger — T-LE-2 Witness / Fact-Ledger Harness cell";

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
        description = "witness-ledger — T-LE-2 Witness / Fact-Ledger Harness cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "witness-ledger";
        license = "Apache-2.0";
        name = "witness-ledger";
        path = "cells/witness-ledger";
        revision = "a46c3a118b37f0cdead2f9b4d0d9538ac21969d5";
        source = "estate-authored harness-programme-20261207/TEMPLATE-SPEC.md §5 (T-LE-2)";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "witness-ledger-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
