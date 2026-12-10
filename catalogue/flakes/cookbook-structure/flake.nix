{
  description = "Boudoir cookbook template: cookbook-structure";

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
        description = "Boudoir cookbook template: cookbook-structure";
        family = "cookbook";
        format = "cookbook-template/1";
        license = "Apache-2.0";
        name = "cookbook-structure";
        path = "catalogue/templates/cookbook-structure.json";
        revision = "6dd062b05fc09c3bd8158b4d5c6e7d7df9965a18e6f768ddd473db4d519732aa";
        source = "boudoir cookbook fold (Owner ruling 2026-12-01)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-cookbook-structure";
        src = ../../templates;
        installPhase = ''
          cp cookbook-structure.json $out
        '';
      };
    };
}
