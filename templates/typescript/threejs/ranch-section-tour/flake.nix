{
  description = "Chaptered scroll-scrubbed Three.js section tour template for the Nice Thoughts Ranch (boudoir catalogue)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f system);
    in
    {
      # Template metadata (boudoir-template/1): the eleven canonical
      # fields, alphabetical. `revision` is the commit this entry's
      # tree was authored against; the registration commit updates it
      # to the landing commit.
      templates.ranch-section-tour = {
        copyrightHolder = "Nice Thoughts Ranch";
        description = "Chaptered scroll-scrubbed Three.js section tour template for the Nice Thoughts Ranch (boudoir catalogue)";
        format = "boudoir-template/1";
        framework = "threejs";
        language = "typescript";
        license = "Apache-2.0";
        name = "ranch-section-tour";
        path = "templates/typescript/threejs/ranch-section-tour";
        revision = "63f8460b0afb9cf4bd696692c92d10c19068b59a";
        source = "estate-authored";
        useCase = "ranch-section-tour";
      };

      packages = forAllSystems (system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.stdenvNoCC.mkDerivation {
            pname = "boudoir-template-ranch-section-tour";
            version = "0.1.0";
            src = ./.;
            dontBuild = true;
            installPhase = ''
              runHook preInstall
              mkdir -p $out/share/boudoir/templates/typescript/threejs/ranch-section-tour
              cp -r template docs README.md flake.nix $out/share/boudoir/templates/typescript/threejs/ranch-section-tour/
              runHook postInstall
            '';
            meta = {
              description = "Chaptered scroll-scrubbed Three.js section tour template for the Nice Thoughts Ranch (boudoir catalogue)";
              license = pkgs.lib.licenses.asl20;
            };
          };
        });
    };
}
