{
  description = "ansible-template — folded template cell";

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
        description = "ansible-template — folded template cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "ansible";
        license = "Apache-2.0";
        name = "ansible-template";
        path = "cells/ansible-template";
        revision = "36f71e730111357ee54ce42b252fb431cd07512b";
        source = "qompassai/ansible-template@19b0c8efb0ad00d29f34aa3d547852da320180e8";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "ansible-template-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
