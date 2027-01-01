{
  description = "intel-openvino — OpenVINO worked examples (derived cell)";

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
        description = "intel-openvino — OpenVINO worked examples (derived cell)";
        format = "wannier-cell/1";
        framework = "none";
        language = "intel-openvino";
        license = "Apache-2.0";
        name = "intel-openvino";
        path = "cells/intel-openvino";
        revision = "67f20b410f477bcefd208dd46cd04e1a58801ce6";
        source = "qompassai/intel@a359a2866218520f95b77ce640b15d6667912711";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "intel-openvino-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
