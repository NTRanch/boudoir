{
  description = "Boudoir haptics template: solenne-haptic-profile";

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
        description = "Boudoir haptics template: solenne-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "solenne-haptic-profile";
        path = "catalogue/templates/solenne-haptic-profile.json";
        revision = "438a0f48f31c9f0c3c22799829a94ab1be755bbf427b0b4c29121485a44568e3";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-solenne-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp solenne-haptic-profile.json $out
        '';
      };
    };
}
