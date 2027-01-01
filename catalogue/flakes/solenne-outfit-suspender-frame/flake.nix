{
  description = "Boudoir clothing template: solenne-outfit-suspender-frame";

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
        description = "Boudoir clothing template: solenne-outfit-suspender-frame";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "solenne-outfit-suspender-frame";
        path = "catalogue/templates/solenne-outfit-suspender-frame.json";
        revision = "e4c91a307a055d73f505a0eb1beb11a1c939ab4daa56560ef9a9f05c05ab8049";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-solenne-outfit-suspender-frame";
        src = ../../templates;
        installPhase = ''
          cp solenne-outfit-suspender-frame.json $out
        '';
      };
    };
}
