{
  description = "Boudoir interaction template: A-01";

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
        description = "Boudoir interaction template: A-01";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "A-01";
        path = "catalogue/templates/A-01.json";
        revision = "498a50a24e285d057c9031350893ef4790567349b72928f0e40f75fca31b375c";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-A-01";
        src = ../../templates;
        installPhase = ''
          cp A-01.json $out
        '';
      };
    };
}
