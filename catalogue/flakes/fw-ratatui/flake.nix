{
  description = "ratatui TUI app (fw-ratatui)";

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
        description = "ratatui TUI app (fw-ratatui)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-ratatui";
        path = "catalogue/templates/fw-ratatui.json";
        revision = "f6f7379ed648d08de0841f924538dc2acfbb88b7b9fd072b26cc39a9f14fb6d9";
        source = "Rust framework templates programme, wave W4 ratatui lane (Owner ruling 2026-12-12 17:49 PT): docs digest from official sources, local-ratatui skill, ardor scaffold build gate, wannier cell registration, boudoir link-record enrolment, theodolite validation";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-ratatui";
        src = ../../templates;
        installPhase = ''
          cp fw-ratatui.json $out
        '';
      };
    };
}
