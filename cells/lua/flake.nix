{
  description = "Lua — folded language cell";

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
        description = "Lua — folded language cell";
        format = "wannier-cell/1";
        framework = "none";
        language = "lua";
        license = "Apache-2.0";
        name = "lua";
        path = "cells/lua";
        revision = "3fd45d149d8dee2be7659956b82da2be5ace5411";
        source = "qompassai/Lua@e813e9f8771886c8832556119c7d9e98bd46a87a";
        useCase = "template";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "lua-template";
        src = ./template;
        installPhase = ''
          mkdir -p $out
          cp -r . $out/
        '';
      };
    };
}
