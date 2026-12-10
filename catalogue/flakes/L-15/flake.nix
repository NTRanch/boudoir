{
  description = "Boudoir interaction template: L-15";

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
        description = "Boudoir interaction template: L-15";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-15";
        path = "catalogue/templates/L-15.json";
        revision = "32febaaf83cc5d59d5e49082b4c37c402fc1424e468787f2f92d7e5d50e02afe";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-15";
        src = ../../templates;
        installPhase = ''
          cp L-15.json $out
        '';
      };
    };
}
