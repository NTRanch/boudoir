{
  description = "Boudoir clothing template: solenne-outfit-warrior-monk-nun";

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
        description = "Boudoir clothing template: solenne-outfit-warrior-monk-nun";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "solenne-outfit-warrior-monk-nun";
        path = "catalogue/templates/solenne-outfit-warrior-monk-nun.json";
        revision = "712d918eb286084abe07428d316ccbd421721a131431fbe4277ec178435d19a7";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-solenne-outfit-warrior-monk-nun";
        src = ../../templates;
        installPhase = ''
          cp solenne-outfit-warrior-monk-nun.json $out
        '';
      };
    };
}
