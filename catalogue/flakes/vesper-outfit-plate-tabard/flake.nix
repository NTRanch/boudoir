{
  description = "Boudoir clothing template: vesper-outfit-plate-tabard";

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
        description = "Boudoir clothing template: vesper-outfit-plate-tabard";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "vesper-outfit-plate-tabard";
        path = "catalogue/templates/vesper-outfit-plate-tabard.json";
        revision = "ff350a8d2ebef1d17cbba7caa960b074cbeab08cdddc4d708361f8d11968b442";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-vesper-outfit-plate-tabard";
        src = ../../templates;
        installPhase = ''
          cp vesper-outfit-plate-tabard.json $out
        '';
      };
    };
}
