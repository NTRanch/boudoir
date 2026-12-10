{
  description = "Boudoir manga template: manga-page-structure";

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
        description = "Boudoir manga template: manga-page-structure";
        family = "manga";
        format = "manga-template/1";
        license = "Apache-2.0";
        name = "manga-page-structure";
        path = "catalogue/templates/manga-page-structure.json";
        revision = "c5ef35f03f84d21e39cbaa4e8eb0e0cd2f22b06a8145aedce8b33b5af55ab9f6";
        source = "local-manga-pages pipeline (spec -> art -> composed page)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-manga-page-structure";
        src = ../../templates;
        installPhase = ''
          cp manga-page-structure.json $out
        '';
      };
    };
}
