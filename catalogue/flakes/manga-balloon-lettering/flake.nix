{
  description = "Boudoir manga template: manga-balloon-lettering";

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
        description = "Boudoir manga template: manga-balloon-lettering";
        family = "manga";
        format = "balloon-template/1";
        license = "Apache-2.0";
        name = "manga-balloon-lettering";
        path = "catalogue/templates/manga-balloon-lettering.json";
        revision = "8a111dfe1168f5273668e0423d6f2adb908ffdbf20da9a24384677afc7f8bf4c";
        source = "local-manga-pages pipeline (spec -> art -> composed page)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-manga-balloon-lettering";
        src = ../../templates;
        installPhase = ''
          cp manga-balloon-lettering.json $out
        '';
      };
    };
}
