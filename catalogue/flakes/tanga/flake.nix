{
  description = "Boudoir clothing template: tanga";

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
        description = "Boudoir clothing template: tanga";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "tanga";
        path = "catalogue/templates/tanga.json";
        revision = "fb98db1918abe63be05e4224ce5f4b435292521b545c98f7606d43cd2c880ba9";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-tanga";
        src = ../../templates;
        installPhase = ''
          cp tanga.json $out
        '';
      };
    };
}
