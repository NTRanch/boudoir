{
  description = "Boudoir interaction template: XVII";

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
        description = "Boudoir interaction template: XVII";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XVII";
        path = "catalogue/templates/XVII.json";
        revision = "54764350f68a76b1f756db631ede189de7792f2f9d5aa4f71f64d18d58733234";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XVII";
        src = ../../templates;
        installPhase = ''
          cp XVII.json $out
        '';
      };
    };
}
