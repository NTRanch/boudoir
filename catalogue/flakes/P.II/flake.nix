{
  description = "Boudoir interaction template: P.II";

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
        description = "Boudoir interaction template: P.II";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "P.II";
        path = "catalogue/templates/P.II.json";
        revision = "f900397dfe9b8ea639a443858684ab992d97c73989c5466e2dacd0739a6603f3";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-P.II";
        src = ../../templates;
        installPhase = ''
          cp P.II.json $out
        '';
      };
    };
}
