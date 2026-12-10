{
  description = "Boudoir manga template: pilot-page-spec";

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
        description = "Boudoir manga template: pilot-page-spec";
        family = "manga";
        format = "manga-page-spec/1";
        license = "Apache-2.0";
        name = "pilot-page-spec";
        path = "catalogue/templates/pilot-page-spec.json";
        revision = "ddf6071e65f322e32830c70c2c99d1a2fc4ea26ccc8071f934ab56d92a309f5c";
        source = "local-manga-pages pipeline (spec -> art -> composed page)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-pilot-page-spec";
        src = ../../templates;
        installPhase = ''
          cp pilot-page-spec.json $out
        '';
      };
    };
}
