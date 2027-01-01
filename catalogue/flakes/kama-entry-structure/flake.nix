{
  description = "Boudoir interaction template: kama-entry-structure";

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
        description = "Boudoir interaction template: kama-entry-structure";
        family = "interaction";
        format = "interaction-template/1";
        license = "Apache-2.0";
        name = "kama-entry-structure";
        path = "catalogue/templates/kama-entry-structure.json";
        revision = "99d19afcc9029c9145d4698618f32b8ddd891e68966c2f1e08b7d6e01059a84f";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-kama-entry-structure";
        src = ../../templates;
        installPhase = ''
          cp kama-entry-structure.json $out
        '';
      };
    };
}
