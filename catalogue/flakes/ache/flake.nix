{
  description = "Ache";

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
        description = "Ache";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "ache";
        path = "catalogue/templates/ache.json";
        revision = "8d5306442dbdbf95415f04a15783972fecd8579c747108f466b75824786f5437";
        source = "boudoir cookbook fold (Owner ruling 2026-12-01)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ache";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-ache";
        src = ../../templates;
        installPhase = ''
          cp ache.json $out
        '';
      };
    };
}
