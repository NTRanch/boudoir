{
  description = "Boudoir interaction template: XXIII";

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
        description = "Boudoir interaction template: XXIII";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XXIII";
        path = "catalogue/templates/XXIII.json";
        revision = "d8cb9827706e7e574eddcb5a042cd3374cf028c1b70834646d20760071e798fd";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XXIII";
        src = ../../templates;
        installPhase = ''
          cp XXIII.json $out
        '';
      };
    };
}
