{
  description = "Boudoir interaction template: XV";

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
        description = "Boudoir interaction template: XV";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XV";
        path = "catalogue/templates/XV.json";
        revision = "a2d8754e45e90bb048dca19749edcd192ebc7b37ffac556e39a6453e53487dba";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XV";
        src = ../../templates;
        installPhase = ''
          cp XV.json $out
        '';
      };
    };
}
