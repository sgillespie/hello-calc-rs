{
  perSystem = { self', ...}: {
    packages.default = self'.packages."hello-calc";
  };
}

