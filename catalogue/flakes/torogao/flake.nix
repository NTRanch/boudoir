{
  description = "Torogao";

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
        description = "Torogao";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "torogao";
        path = "catalogue/templates/torogao.json";
        revision = "2900f6f1fa6e3075cdb0e105cd3f5d594f7e05cd7e4936809640e66297252875";
        source = "boudoir cookbook fold (Owner ruling 2026-12-01)";
        status = "enrolled";
        target = "https://github.com/NTRanch/torogao";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-torogao";
        src = ../../templates;
        installPhase = ''
          cp torogao.json $out
        '';
      };
    };
}
