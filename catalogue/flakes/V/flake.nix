{
  description = "Boudoir interaction template: V";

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
        description = "Boudoir interaction template: V";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "V";
        path = "catalogue/templates/V.json";
        revision = "878062a27d7686c5c64ba3badb3745efc02b6ecaa9534b89ed3c9ca94983a0b9";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-V";
        src = ../../templates;
        installPhase = ''
          cp V.json $out
        '';
      };
    };
}
