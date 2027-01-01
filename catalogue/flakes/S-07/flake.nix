{
  description = "Boudoir interaction template: S-07";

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
        description = "Boudoir interaction template: S-07";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "S-07";
        path = "catalogue/templates/S-07.json";
        revision = "5257aa11dd648dcd874a1085d10bf7f127506dbf965146ecda56c135a8fa2d22";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-S-07";
        src = ../../templates;
        installPhase = ''
          cp S-07.json $out
        '';
      };
    };
}
