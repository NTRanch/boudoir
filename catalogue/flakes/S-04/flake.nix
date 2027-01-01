{
  description = "Boudoir interaction template: S-04";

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
        description = "Boudoir interaction template: S-04";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "S-04";
        path = "catalogue/templates/S-04.json";
        revision = "836d60dc63715a51964a815c515569632f070e01b8ee4e3fa6a00a83dda7abd8";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-S-04";
        src = ../../templates;
        installPhase = ''
          cp S-04.json $out
        '';
      };
    };
}
