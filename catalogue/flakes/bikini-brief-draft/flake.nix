{
  description = "Boudoir clothing-build template: bikini-brief-draft";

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
        description = "Boudoir clothing-build template: bikini-brief-draft";
        family = "clothing-build";
        format = "garment-draft/1";
        license = "Apache-2.0";
        name = "bikini-brief-draft";
        path = "catalogue/templates/bikini-brief-draft.json";
        revision = "61801215f8d1b53fc844a8473391fd5fa04db43e17264fc9e58ab861d1903470";
        source = "G-W1 clothing foundry — torogao-garment-build F1 fixture (bikini-brief x seed-body-generic)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bikini-brief-draft";
        src = ../../templates;
        installPhase = ''
          cp bikini-brief-draft.json $out
        '';
      };
    };
}
