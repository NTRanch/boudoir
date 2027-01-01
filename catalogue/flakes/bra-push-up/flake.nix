{
  description = "Boudoir clothing template: bra-push-up";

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
        description = "Boudoir clothing template: bra-push-up";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bra-push-up";
        path = "catalogue/templates/bra-push-up.json";
        revision = "bf52fd2b7978f1e9afae30f404b2e0e0915ea65abb0cd2043b176558edde3995";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bra-push-up";
        src = ../../templates;
        installPhase = ''
          cp bra-push-up.json $out
        '';
      };
    };
}
