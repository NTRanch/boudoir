{
  description = "Bevy game scene (fw-bevy)";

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
        description = "Bevy game scene (fw-bevy)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-bevy";
        path = "catalogue/templates/fw-bevy.json";
        revision = "4e72016bed372391f8efb01c8eca65b8d9f54a33680e7e8f6f2cd2d60559dd5a";
        source = "Rust framework templates programme, wave W4 Bevy lane (Owner ruling 2026-12-12 17:49 PT): docs digest from official sources, local-bevy skill, ardor scaffold build gate, wannier cell registration, boudoir link-record enrolment, theodolite validation";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-bevy";
        src = ../../templates;
        installPhase = ''
          cp fw-bevy.json $out
        '';
      };
    };
}
