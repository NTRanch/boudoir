{
  description = "Boudoir interaction template: XIX";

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
        description = "Boudoir interaction template: XIX";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XIX";
        path = "catalogue/templates/XIX.json";
        revision = "dbe533be65501c82ed947d23224930c74ac9726e670ed40999aa3bed7a2a99ec";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XIX";
        src = ../../templates;
        installPhase = ''
          cp XIX.json $out
        '';
      };
    };
}
