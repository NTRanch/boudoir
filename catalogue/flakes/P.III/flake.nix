{
  description = "Boudoir interaction template: P.III";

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
        description = "Boudoir interaction template: P.III";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "P.III";
        path = "catalogue/templates/P.III.json";
        revision = "62497a6eea8bb33455ce6a8d0ff2f1e03266aa6e6d6f214c4a2889c9f58fe799";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-P.III";
        src = ../../templates;
        installPhase = ''
          cp P.III.json $out
        '';
      };
    };
}
