{
  description = "Boudoir interaction template: IV";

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
        description = "Boudoir interaction template: IV";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "IV";
        path = "catalogue/templates/IV.json";
        revision = "67398fd5dd8cf744986a90710193cd856df46b31f504a7bd816ceebe8d1d30c4";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-IV";
        src = ../../templates;
        installPhase = ''
          cp IV.json $out
        '';
      };
    };
}
