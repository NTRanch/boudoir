{
  description = "Boudoir clothing template: harness-belt";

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
        description = "Boudoir clothing template: harness-belt";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "harness-belt";
        path = "catalogue/templates/harness-belt.json";
        revision = "3a549b3ef7b926435d387e0d30108a1b123c805dde1a2572ac5bd927a7b1046c";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-harness-belt";
        src = ../../templates;
        installPhase = ''
          cp harness-belt.json $out
        '';
      };
    };
}
