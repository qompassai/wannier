{
  description = "sfw-media-presets — T-MQ-3 SFW Media Preset Pack cell";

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
        description = "sfw-media-presets — T-MQ-3 SFW Media Preset Pack cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "sfw-media-presets";
        license = "Apache-2.0";
        name = "sfw-media-presets";
        path = "cells/sfw-media-presets";
        revision = "a46c3a118b37f0cdead2f9b4d0d9538ac21969d5";
        source = "estate-authored harness-programme-20261207/TEMPLATE-SPEC.md §8 (T-MQ-3)";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "sfw-media-presets-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
