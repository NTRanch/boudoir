{
  description = "Boudoir clothing template: lana-outfit-maid";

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
        description = "Boudoir clothing template: lana-outfit-maid";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "lana-outfit-maid";
        path = "catalogue/templates/lana-outfit-maid.json";
        revision = "909ac4834275a8aac993f3da81d4e85bf025beb2591da3d5dafc619814ea0e74";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lana-outfit-maid";
        src = ../../templates;
        installPhase = ''
          cp lana-outfit-maid.json $out
        '';
      };
    };
}
