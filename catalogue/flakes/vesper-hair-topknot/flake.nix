{
  description = "Boudoir clothing template: vesper-hair-topknot";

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
        description = "Boudoir clothing template: vesper-hair-topknot";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "vesper-hair-topknot";
        path = "catalogue/templates/vesper-hair-topknot.json";
        revision = "27a32cd3cd0b2084a07af4a620ad9163a67ddd866f9f70b0c716e058d9537a59";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-vesper-hair-topknot";
        src = ../../templates;
        installPhase = ''
          cp vesper-hair-topknot.json $out
        '';
      };
    };
}
