{
  description = "Boudoir clothing template: lux-outfit-magenta-dress";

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
        description = "Boudoir clothing template: lux-outfit-magenta-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "lux-outfit-magenta-dress";
        path = "catalogue/templates/lux-outfit-magenta-dress.json";
        revision = "603c183e4ad8df2f9e071eb3f8e441ee023278aaed52b7dafdf00ea812c54811";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lux-outfit-magenta-dress";
        src = ../../templates;
        installPhase = ''
          cp lux-outfit-magenta-dress.json $out
        '';
      };
    };
}
