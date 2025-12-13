{
  perSystem =
    { pkgs, ... }:
    let
      mkDerivation = {
        nativeBuildInputs = with pkgs; [ pkg-config ];
        buildInputs = with pkgs; [
          gtk4
          gtk4-layer-shell
        ];
      };
    in
    {
      nci = {
        projects.project = {
          path = ../.;
          export = true;
        };
        crates = {
          desktop-shell = {
            drvConfig = {
              inherit mkDerivation;
            };
            depsDrvConfig = {
              inherit mkDerivation;
            };
          };
        };
      };

    };
}
