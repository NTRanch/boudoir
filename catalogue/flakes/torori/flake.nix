{
  description = "Torori";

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
        description = "Torori";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "torori";
        path = "catalogue/templates/torori.json";
        revision = "738a700e890066c84bb683917c956374ca28f7354c4ed562c1d5d0f911ef2a03";
        source = "boudoir cookbook fold (Owner ruling 2026-12-01)";
        status = "enrolled";
        target = "https://github.com/NTRanch/torori";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-torori";
        src = ../../templates;
        installPhase = ''
          cp torori.json $out
        '';
      };
    };
}
