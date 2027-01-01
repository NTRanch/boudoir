{
  description = "Boudoir interaction template: XIII";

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
        description = "Boudoir interaction template: XIII";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XIII";
        path = "catalogue/templates/XIII.json";
        revision = "10de38497ab21f43da36598f630e925e91e961368760078bbd7dda117400b174";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XIII";
        src = ../../templates;
        installPhase = ''
          cp XIII.json $out
        '';
      };
    };
}
