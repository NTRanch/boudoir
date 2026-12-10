{
  description = "Boudoir clothing template: bra-full-cup";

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
        description = "Boudoir clothing template: bra-full-cup";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bra-full-cup";
        path = "catalogue/templates/bra-full-cup.json";
        revision = "8b789223016cbd3dc3a68abf3f60aa2e8153b4923098d8cd1a0b33ff1f9dbd13";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bra-full-cup";
        src = ../../templates;
        installPhase = ''
          cp bra-full-cup.json $out
        '';
      };
    };
}
