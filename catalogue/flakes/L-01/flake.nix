{
  description = "Boudoir interaction template: L-01";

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
        description = "Boudoir interaction template: L-01";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-01";
        path = "catalogue/templates/L-01.json";
        revision = "c042a9bc3b9e35327c540d3c0b7f3d6487d999bed8cf76df3428b1fb847f70e2";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-01";
        src = ../../templates;
        installPhase = ''
          cp L-01.json $out
        '';
      };
    };
}
