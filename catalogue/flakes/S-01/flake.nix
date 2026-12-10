{
  description = "Boudoir interaction template: S-01";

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
        description = "Boudoir interaction template: S-01";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "S-01";
        path = "catalogue/templates/S-01.json";
        revision = "61cf366042bdc7096e32e09c5aa5f9848e8f5870b5175d0c95f3d318a7ab0ae1";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-S-01";
        src = ../../templates;
        installPhase = ''
          cp S-01.json $out
        '';
      };
    };
}
