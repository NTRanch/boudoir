{
  description = "Boudoir clothing template: full-slip";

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
        description = "Boudoir clothing template: full-slip";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "full-slip";
        path = "catalogue/templates/full-slip.json";
        revision = "a8fd475151209197cc147f97c67c24bee836c228413bb91d0ea3a42b4604c0a1";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-full-slip";
        src = ../../templates;
        installPhase = ''
          cp full-slip.json $out
        '';
      };
    };
}
