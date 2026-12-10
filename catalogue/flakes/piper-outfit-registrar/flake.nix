{
  description = "Boudoir clothing template: piper-outfit-registrar";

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
        description = "Boudoir clothing template: piper-outfit-registrar";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "piper-outfit-registrar";
        path = "catalogue/templates/piper-outfit-registrar.json";
        revision = "7e8a266a9108ca16be36d01cf535982d3ff917b6c677ffe7427a8e37a497346e";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-piper-outfit-registrar";
        src = ../../templates;
        installPhase = ''
          cp piper-outfit-registrar.json $out
        '';
      };
    };
}
