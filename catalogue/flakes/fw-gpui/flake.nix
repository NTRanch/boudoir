{
  description = "GPUI dual-surface app (fw-gpui)";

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
        description = "GPUI dual-surface app (fw-gpui)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-gpui";
        path = "catalogue/templates/fw-gpui.json";
        revision = "771dfb65d6e1fb2644c4777b0222ea7b281a5ec88aa039a18c445847aee5b440";
        source = "GPUI template + verifier pass (2026-12-15)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-gpui";
        src = ../../templates;
        installPhase = ''
          cp fw-gpui.json $out
        '';
      };
    };
}
