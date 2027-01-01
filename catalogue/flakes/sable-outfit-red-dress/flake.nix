{
  description = "Boudoir clothing template: sable-outfit-red-dress";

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
        description = "Boudoir clothing template: sable-outfit-red-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "sable-outfit-red-dress";
        path = "catalogue/templates/sable-outfit-red-dress.json";
        revision = "ae5ce6267d03205723d75cc364fa500c5653040f63572f902815c626d288b3bf";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-sable-outfit-red-dress";
        src = ../../templates;
        installPhase = ''
          cp sable-outfit-red-dress.json $out
        '';
      };
    };
}
