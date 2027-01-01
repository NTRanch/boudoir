{
  description = "Ardor";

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
        description = "Ardor";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "ardor";
        path = "catalogue/templates/ardor.json";
        revision = "3cf57594f6c564c2fc2fa2192195f0e67b6070b7780335dcfc9f9a2dda705551";
        source = "boudoir cookbook fold (Owner ruling 2026-12-01)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-ardor";
        src = ../../templates;
        installPhase = ''
          cp ardor.json $out
        '';
      };
    };
}
