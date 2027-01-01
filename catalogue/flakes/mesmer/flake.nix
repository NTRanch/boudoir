{
  description = "Mesmer";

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
        description = "Mesmer";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "mesmer";
        path = "catalogue/templates/mesmer.json";
        revision = "4b0c5c3a347635263f5869161482b5d0d300911e842600f725419ea8601210eb";
        source = "boudoir pipeline validation programme, TEMPLATE lane (Owner commission 2026-12-07)";
        status = "enrolled";
        target = "https://github.com/NTRanch/mesmer";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-mesmer";
        src = ../../templates;
        installPhase = ''
          cp mesmer.json $out
        '';
      };
    };
}
