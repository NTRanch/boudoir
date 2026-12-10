{
  description = "Boudoir clothing template: brazilian";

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
        description = "Boudoir clothing template: brazilian";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "brazilian";
        path = "catalogue/templates/brazilian.json";
        revision = "aadd5e07051a64a8b1515bcae088fbcdacfdf5b497b44eb765104e765eef65a5";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-brazilian";
        src = ../../templates;
        installPhase = ''
          cp brazilian.json $out
        '';
      };
    };
}
