{
  description = "Boudoir clothing template: sadie-outfit-emerald-dress";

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
        description = "Boudoir clothing template: sadie-outfit-emerald-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "sadie-outfit-emerald-dress";
        path = "catalogue/templates/sadie-outfit-emerald-dress.json";
        revision = "3e3c1b8258cdbf65c422213e680c2aae33c04bb1d9ecfc1431586cfd343ba736";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-sadie-outfit-emerald-dress";
        src = ../../templates;
        installPhase = ''
          cp sadie-outfit-emerald-dress.json $out
        '';
      };
    };
}
