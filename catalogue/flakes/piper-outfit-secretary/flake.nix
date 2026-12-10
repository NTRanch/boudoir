{
  description = "Boudoir clothing template: piper-outfit-secretary";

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
        description = "Boudoir clothing template: piper-outfit-secretary";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "piper-outfit-secretary";
        path = "catalogue/templates/piper-outfit-secretary.json";
        revision = "91a2554004d9a3ff668751c5b266365e2f4d70ec88ab5cba4c8dfae9987e9a36";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-piper-outfit-secretary";
        src = ../../templates;
        installPhase = ''
          cp piper-outfit-secretary.json $out
        '';
      };
    };
}
