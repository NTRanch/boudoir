{
  description = "Boudoir interaction template: IX";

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
        copyrightHolder = "Nice Thoughts Ranch";
        description = "Boudoir interaction template: IX";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "IX";
        path = "catalogue/templates/IX.json";
        revision = "3b7073617f529b77edec4d9bac0791567a6052b85034b41d726a0901c33a2020";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-IX";
        src = ../../templates;
        installPhase = ''
          cp IX.json $out
        '';
      };
    };
}
