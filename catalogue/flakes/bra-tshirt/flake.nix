{
  description = "Boudoir clothing template: bra-tshirt";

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
        description = "Boudoir clothing template: bra-tshirt";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bra-tshirt";
        path = "catalogue/templates/bra-tshirt.json";
        revision = "56e032a0974af72d7180ec0e1f732fde0e465f8455dd9604e88e48d3e9a9e39e";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bra-tshirt";
        src = ../../templates;
        installPhase = ''
          cp bra-tshirt.json $out
        '';
      };
    };
}
