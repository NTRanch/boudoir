{
  description = "Boudoir haptics template: yuna-haptic-profile";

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
        description = "Boudoir haptics template: yuna-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "yuna-haptic-profile";
        path = "catalogue/templates/yuna-haptic-profile.json";
        revision = "b07168a3f86fabff875639af2aea71b84d6ae79ce44b7d47095dd6386df677cb";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-yuna-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp yuna-haptic-profile.json $out
        '';
      };
    };
}
