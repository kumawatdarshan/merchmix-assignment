{
  pkgs,
  process-compose-flake,
  services-flake,
}:
(import process-compose-flake.lib {inherit pkgs;}).makeProcessCompose {
  modules = [
    services-flake.processComposeModules.default
    {
      services.redis."default" = {
        enable = true;
        port = 6379;
      };
    }
  ];
}
