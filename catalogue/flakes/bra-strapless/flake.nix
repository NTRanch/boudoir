{
  description = "Boudoir clothing template: bra-strapless";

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
        description = "Boudoir clothing template: bra-strapless";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bra-strapless";
        path = "catalogue/templates/bra-strapless.json";
        revision = "9caf8ecf88b3cab5db1955509f2eee9b30168a21ecf3e2566c737e69a4a088d6";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bra-strapless";
        src = ../../templates;
        installPhase = ''
          cp bra-strapless.json $out
        '';
      };
    };
}
