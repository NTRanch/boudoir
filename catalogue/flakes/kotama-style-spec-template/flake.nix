{
  description = "Boudoir kotama-style template: kotama-style-spec-template";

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
        description = "Boudoir kotama-style template: kotama-style-spec-template";
        family = "kotama-style";
        format = "kotama-style-spec/1";
        license = "Apache-2.0";
        name = "kotama-style-spec-template";
        path = "catalogue/templates/kotama-style-spec-template.json";
        revision = "496d7bade7008f87ab5120a1adca79db3fdbda188020bcd41f9f2b5bb4b8218b";
        source = "local-kotama-style pipeline (Kotama-style register stage of local-character-art-production)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-kotama-style-spec-template";
        src = ../../templates;
        installPhase = ''
          cp kotama-style-spec-template.json $out
        '';
      };
    };
}
