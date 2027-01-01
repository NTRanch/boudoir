{
  description = "Strobe";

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
        description = "Strobe";
        family = "style-template";
        format = "strobe-style/1";
        license = "Apache-2.0";
        name = "strobe-style";
        path = "catalogue/templates/strobe-style.json";
        revision = "d23aa7489100fd297c7654eb7bb2bff70023ebbc863e5f0c13f642ed43e511a4";
        source = "style-templates lane 20261204, Strobe arm 2026-12-05 (the rev5 keeper-census method of the Desperado restyle, generalised on Owner commission; Strobe census under Owner per-instance go-ahead, decision walk item 3, 2026-12-05 02:54 PT)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-strobe-style";
        src = ../../templates;
        installPhase = ''
          cp strobe-style.json $out
        '';
      };
    };
}
