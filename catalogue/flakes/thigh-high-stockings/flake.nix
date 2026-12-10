{
  description = "Boudoir clothing template: thigh-high-stockings";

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
        description = "Boudoir clothing template: thigh-high-stockings";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "thigh-high-stockings";
        path = "catalogue/templates/thigh-high-stockings.json";
        revision = "e49b504fea2e9063e71b956efa30a2dce48b97040c31a9e48edc4ba44febacbd";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-thigh-high-stockings";
        src = ../../templates;
        installPhase = ''
          cp thigh-high-stockings.json $out
        '';
      };
    };
}
