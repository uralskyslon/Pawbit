# Arch Linux

Download the .pkg.tar.zst package from the [latest release](https://github.com/uralskyslon/Pawbit/releases/latest), then install it with:

~~~
sudo pacman -U Pawbit-Arch-x86_64.pkg.tar.zst
~~~

To build from source, install Rust, GTK 3 and libX11, then run `makepkg -si` in this directory after the release tag exists. The PKGBUILD downloads the matching source archive.

The app stores its data in `$XDG_DATA_HOME/pawbit` or `~/.local/share/pawbit`. Put custom collection folders inside `collections` and use the pack checker in the menu. Autostart uses the XDG autostart directory.

X11 supports the floating window and global input counting. Wayland restricts global input and window placement, so only clicks on the companion are counted and the compositor controls placement. Tray visibility depends on the desktop environment and its tray support. Use an X11 session for the full desktop behavior.

The app can download updates. Installing an Arch package requires the system package manager and may prompt for authorization through polkit.

