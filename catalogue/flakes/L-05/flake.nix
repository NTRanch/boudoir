{
  description = "Boudoir interaction template: L-05";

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
        description = "Boudoir interaction template: L-05";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-05";
        path = "catalogue/templates/L-05.json";
        revision = "c28546b6f066a3a1afac9637a5b9684e29619181caf445f237c167c2b1e69b0f";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-05";
        src = ../../templates;
        installPhase = ''
          cp L-05.json $out
        '';
      };
    };
}
