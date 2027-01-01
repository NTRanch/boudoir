{
  description = "Boudoir clothing template: umbra-outfit-black-cloth";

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
        description = "Boudoir clothing template: umbra-outfit-black-cloth";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "umbra-outfit-black-cloth";
        path = "catalogue/templates/umbra-outfit-black-cloth.json";
        revision = "e2b5cb6dcb7f0d1974ef59e9c3b717b4c448d9a245fbda9b783cb682332dda03";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-umbra-outfit-black-cloth";
        src = ../../templates;
        installPhase = ''
          cp umbra-outfit-black-cloth.json $out
        '';
      };
    };
}
