{
  description = "Boudoir clothing template: solenne-outfit-contest-dress";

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
        description = "Boudoir clothing template: solenne-outfit-contest-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "solenne-outfit-contest-dress";
        path = "catalogue/templates/solenne-outfit-contest-dress.json";
        revision = "abf2a99a31eb84b14270c877aae66e57e119194e58c731071e2dd3a3efe54825";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-solenne-outfit-contest-dress";
        src = ../../templates;
        installPhase = ''
          cp solenne-outfit-contest-dress.json $out
        '';
      };
    };
}
