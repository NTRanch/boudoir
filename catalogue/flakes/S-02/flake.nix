{
  description = "Boudoir interaction template: S-02";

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
        description = "Boudoir interaction template: S-02";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "S-02";
        path = "catalogue/templates/S-02.json";
        revision = "60d09013f0a460b684c6b507c3430483ae9cbaad5dd59c8ba675fe7079041a65";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-S-02";
        src = ../../templates;
        installPhase = ''
          cp S-02.json $out
        '';
      };
    };
}
