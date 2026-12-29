{
  lib,
  stdenv,
  rustPlatform,
  importNpmLock,
  cargo-tauri,
  nodejs_22,
  pkg-config,
  wrapGAppsHook4,
  python3,
  at-spi2-atk,
  atkmm,
  cairo,
  gdk-pixbuf,
  glib,
  gtk3,
  harfbuzz,
  librsvg,
  libsoup_3,
  openssl,
  pango,
  libayatana-appindicator,
  udev,
  webkitgtk_4_1,
  ...
}:
rustPlatform.buildRustPackage (finalAttrs: {
  pname = "chrome-ec-control";
  version = (builtins.fromJSON (builtins.readFile (finalAttrs.src + "/package-lock.json"))).version;
  src = ./.;

  cargoDeps = rustPlatform.importCargoLock {
    lockFile = ./src-tauri/Cargo.lock;
  };

  npmDeps = importNpmLock {
    npmRoot = ./.;
  };

  postPatch = ''
    substituteInPlace $cargoDepsCopy/libappindicator-sys-*/src/lib.rs \
      --replace-fail "libayatana-appindicator3.so.1" "${libayatana-appindicator}/lib/libayatana-appindicator3.so.1"
  '';

  nativeBuildInputs = [
    cargo-tauri.hook
    nodejs_22
    importNpmLock.npmConfigHook
    pkg-config
    wrapGAppsHook4
    python3
  ];

  buildInputs = [
    at-spi2-atk
    atkmm
    cairo
    gdk-pixbuf
    glib
    gtk3
    harfbuzz
    librsvg
    libsoup_3
    openssl
    pango
  ]
  ++ lib.optionals stdenv.hostPlatform.isLinux [
    libayatana-appindicator
    udev
    webkitgtk_4_1
  ];

  cargoRoot = "src-tauri";
  buildAndTestSubdir = finalAttrs.cargoRoot;
  doCheck = false;

  postInstall = ''
    install -Dm644 src-tauri/linux/chrome-ec-control.desktop \
      $out/share/applications/chrome-ec-control.desktop
    install -Dm644 src-tauri/linux/70-chrome-ec-control.rules \
      $out/lib/udev/rules.d/70-chrome-ec-control.rules
  '';

  meta = with lib; {
    description = "Chrome EC diagnostics and tuning for ChromeOS devices running Windows or Linux";
    homepage = "https://github.com/MrChromebox/ChromeEC-Control";
    license = licenses.gpl3;
    platforms = [
      "x86_64-linux"
      "aarch64-linux"
    ];
  };
})
