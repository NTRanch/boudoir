{
  description = "Boudoir interaction template: VIII";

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
        description = "Boudoir interaction template: VIII";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "VIII";
        path = "catalogue/templates/VIII.json";
        revision = "5a90162fca8762992678bc51432d95dad55023bf16e68c86f2fa240ac676e9f1";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-VIII";
        src = ../../templates;
        installPhase = ''
          cp VIII.json $out
        '';
      };
    };
}
