{
  perSystem =
    { pkgs, ... }:
    {
      nci = {
        projects.project = {
          path = ../.;
          export = true;
        };
        crates = {
          my-crate = {
            drvConfig = {
            };
          };
        };
      };

    };
}
