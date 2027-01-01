{
  description = "egui desktop app (fw-egui)";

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
        description = "egui desktop app (fw-egui)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-egui";
        path = "catalogue/templates/fw-egui.json";
        revision = "abfc4ffb64e4358405db496a60cd3df832aca5f4c64a653191182d0222971f68";
        source = "Rust framework templates programme, wave W3 egui lane (Owner ruling 2026-12-12 17:49 PT): docs digest from official sources, local-egui skill, ardor scaffold build gate, wannier cell registration, boudoir link-record enrolment, theodolite validation";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-egui";
        src = ../../templates;
        installPhase = ''
          cp fw-egui.json $out
        '';
      };
    };
}
