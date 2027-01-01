{
  description = "Boudoir expression template: fac-panel-subset-sable";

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
        description = "Boudoir expression template: fac-panel-subset-sable";
        family = "expression";
        format = "expression-adaptation/1";
        license = "Apache-2.0";
        name = "fac-panel-subset-sable";
        path = "catalogue/templates/fac-panel-subset-sable.json";
        revision = "c27e6eb552ea22d32a668a1290c8fa6003123f3db2bc7fcc5d7a464dd88ae182";
        source = "panel-completion cure";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fac-panel-subset-sable";
        src = ../../templates;
        installPhase = ''
          cp fac-panel-subset-sable.json $out
        '';
      };
    };
}
