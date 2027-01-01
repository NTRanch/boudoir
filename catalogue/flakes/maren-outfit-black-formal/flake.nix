{
  description = "Boudoir clothing template: maren-outfit-black-formal";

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
        description = "Boudoir clothing template: maren-outfit-black-formal";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "maren-outfit-black-formal";
        path = "catalogue/templates/maren-outfit-black-formal.json";
        revision = "ec2883045518cc8ce0d44c5741990c220313ac57037b98ca866c98b849123995";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-maren-outfit-black-formal";
        src = ../../templates;
        installPhase = ''
          cp maren-outfit-black-formal.json $out
        '';
      };
    };
}
