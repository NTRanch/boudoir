{
  description = "Boudoir clothing-build template: bikini-brief-fit-report";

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
        description = "Boudoir clothing-build template: bikini-brief-fit-report";
        family = "clothing-build";
        format = "garment-fit-report/1";
        license = "Apache-2.0";
        name = "bikini-brief-fit-report";
        path = "catalogue/templates/bikini-brief-fit-report.json";
        revision = "b5698a2d3404e137b7b24fe7bbc6a99e0cb8b22bba76b3eb232372eeb274f5c3";
        source = "G-W1 clothing foundry — torogao-garment-build F1 fixture (bikini-brief x seed-body-generic)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bikini-brief-fit-report";
        src = ../../templates;
        installPhase = ''
          cp bikini-brief-fit-report.json $out
        '';
      };
    };
}
