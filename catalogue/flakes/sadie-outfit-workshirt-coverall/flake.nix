{
  description = "Boudoir clothing template: sadie-outfit-workshirt-coverall";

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
        description = "Boudoir clothing template: sadie-outfit-workshirt-coverall";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "sadie-outfit-workshirt-coverall";
        path = "catalogue/templates/sadie-outfit-workshirt-coverall.json";
        revision = "390e62b8690ae3dd7a54c7832d87e6f35395625315a56512ae1a81c79260e02e";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-sadie-outfit-workshirt-coverall";
        src = ../../templates;
        installPhase = ''
          cp sadie-outfit-workshirt-coverall.json $out
        '';
      };
    };
}
