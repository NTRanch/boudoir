{
  description = "Neemu";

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
        description = "Neemu";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "neemu";
        path = "catalogue/templates/neemu.json";
        revision = "5c0f5609287512c2efb6d28fe37fb6e9a64f0726942d42209d2c3667230dadad";
        source = "boudoir cookbook fold (Owner ruling 2026-12-01)";
        status = "enrolled";
        target = "https://github.com/NTRanch/neemu";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-neemu";
        src = ../../templates;
        installPhase = ''
          cp neemu.json $out
        '';
      };
    };
}
