# Changelog

## 0.14.0

A redesigned interface on Linux, Windows and Android.

### Library

- Dark, cover-first design with a grid that adapts from 2 to 6 columns
- "Continue reading" card for the last opened title
- Navigation at the bottom on phones and at the side on wide screens
- One "+" button for adding files, importing folders and creating folders
- Long-press (or the "⋮" button, or right click) for favorites, removing from
  Reading and selecting items

### Reader

- Pages fill the screen and the controls hide themselves
- Tap the left or right side, or swipe, to turn pages
- Pinch or double-tap to zoom; Ctrl + mouse wheel on desktop
- Page slider, with a page number field when you tap the counter
- View modes, contents, bookmarks and text settings in bottom sheets
- The old page stays visible until the next one is ready

### Controls

- The Android Back button closes one layer at a time
- Desktop keys: arrows, Page Up/Down and Space turn pages, Esc goes back,
  F toggles full screen

### Fixed

- The Linux launcher now works when started through the `reader` shortcut
  created by `Install-Reader.sh` (it previously could not find the program).

### Upgrading

**Android:** this APK is signed with a different development key than the APK
published with 0.13.0, so Android will not install it over that version.
Uninstall the old app first. Uninstalling deletes the library, favorites,
bookmarks and reading progress; your original files on the device are not
deleted unless an early version copied them into the app's private storage.

**Linux and Windows:** the library, favorites, bookmarks and reading progress
are kept.

## 0.13.0

First public open-source release.
