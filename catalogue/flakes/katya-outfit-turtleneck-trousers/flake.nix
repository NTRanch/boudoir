{
  description = "Boudoir clothing template: katya-outfit-turtleneck-trousers";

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
        description = "Boudoir clothing template: katya-outfit-turtleneck-trousers";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "katya-outfit-turtleneck-trousers";
        path = "catalogue/templates/katya-outfit-turtleneck-trousers.json";
        revision = "a73a0e16df98818dbcacb97f84ff233a0a0fc6978a0457cd72c772e1441f3a8d";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-katya-outfit-turtleneck-trousers";
        src = ../../templates;
        installPhase = ''
          cp katya-outfit-turtleneck-trousers.json $out
        '';
      };
    };
}
