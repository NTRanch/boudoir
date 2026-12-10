{
  description = "Boudoir interaction template: S-06";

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
        description = "Boudoir interaction template: S-06";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "S-06";
        path = "catalogue/templates/S-06.json";
        revision = "ce5a5b0fed04854ccd2f9e8a010b12e269827d1c8f96c211c009aa55e3b7947d";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-S-06";
        src = ../../templates;
        installPhase = ''
          cp S-06.json $out
        '';
      };
    };
}
