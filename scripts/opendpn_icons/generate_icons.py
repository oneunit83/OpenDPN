#!/usr/bin/env python3
"""
OpenDPN Icon Generator
Converts SVG sources to platform-specific PNGs

Requirements:
    pip install cairosvg pillow

Usage:
    python generate_icons.py
"""

import os
import json
from pathlib import Path

try:
    import cairosvg
    from PIL import Image
except ImportError:
    print("Install dependencies: pip install cairosvg pillow")
    raise

BASE = Path(__file__).parent
OUT = BASE / "generated"
OUT.mkdir(exist_ok=True)


def svg_to_png(svg_path: Path, png_path: Path, size: int):
    """Render SVG to PNG at given size."""
    cairosvg.svg2png(
        url=str(svg_path),
        write_to=str(png_path),
        output_width=size,
        output_height=size,
    )
    print(f"  {png_path.name} ({size}x{size})")


def generate_android():
    print("\n[Android]")
    d = OUT / "android"
    d.mkdir(exist_ok=True)
    # Foreground/background already in drawable SVG
    # Generate mipmap PNGs
    sizes = {
        "mdpi": 48,
        "hdpi": 72,
        "xhdpi": 96,
        "xxhdpi": 144,
        "xxxhdpi": 192,
    }
    for dpi, size in sizes.items():
        folder = d / f"mipmap-{dpi}"
        folder.mkdir(exist_ok=True)
        svg_to_png(BASE / "ios/AppIcon.appiconset/icon.svg", folder / "ic_launcher.png", size)
        svg_to_png(BASE / "ios/AppIcon.appiconset/icon.svg", folder / "ic_launcher_round.png", size)
    # Store icon
    svg_to_png(BASE / "ios/AppIcon.appiconset/icon.svg", d / "play_store_512.png", 512)


def generate_ios():
    print("\n[iOS]")
    d = OUT / "ios/AppIcon.appiconset"
    d.mkdir(parents=True, exist_ok=True)
    with open(BASE / "ios/AppIcon.appiconset/Contents.json") as f:
        contents = json.load(f)
    for img in contents["images"]:
        fname = img["filename"]
        size = float(img["size"].split("x")[0])
        scale = int(img["scale"].replace("x", ""))
        px = int(size * scale)
        svg_to_png(BASE / "ios/AppIcon.appiconset/icon.svg", d / fname, px)
    # Copy Contents.json
    import shutil
    shutil.copy(BASE / "ios/AppIcon.appiconset/Contents.json", d / "Contents.json")


def generate_macos():
    print("\n[macOS]")
    d = OUT / "macos/AppIcon.appiconset"
    d.mkdir(parents=True, exist_ok=True)
    with open(BASE / "macos/AppIcon.appiconset/Contents.json") as f:
        contents = json.load(f)
    for img in contents["images"]:
        fname = img["filename"]
        size = int(img["size"].split("x")[0])
        scale = int(img["scale"].replace("x", ""))
        px = size * scale
        svg_to_png(BASE / "macos/AppIcon.appiconset/icon.svg", d / fname, px)
    import shutil
    shutil.copy(BASE / "macos/AppIcon.appiconset/Contents.json", d / "Contents.json")


def generate_windows():
    print("\n[Windows]")
    d = OUT / "windows"
    d.mkdir(exist_ok=True)
    sizes = [16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 128, 180, 256]
    for size in sizes:
        svg_to_png(BASE / "windows/icon.svg", d / f"icon_{size}x{size}.png", size)
    # ICO generation requires pillow-ico plugin or external tool
    print("  (Use png2ico or icotool to combine into .ico)")


def generate_web():
    print("\n[Web]")
    d = OUT / "web"
    d.mkdir(exist_ok=True)
    svg_to_png(BASE / "web/favicon.svg", d / "favicon-16x16.png", 16)
    svg_to_png(BASE / "web/favicon.svg", d / "favicon-32x32.png", 32)
    svg_to_png(BASE / "web/apple-touch-icon.svg", d / "apple-touch-icon.png", 180)
    svg_to_png(BASE / "ios/AppIcon.appiconset/icon.svg", d / "android-chrome-192x192.png", 192)
    svg_to_png(BASE / "ios/AppIcon.appiconset/icon.svg", d / "android-chrome-512x512.png", 512)
    svg_to_png(BASE / "ios/AppIcon.appiconset/icon.svg", d / "mstile-150x150.png", 150)
    # Copy SVGs
    import shutil
    shutil.copy(BASE / "web/favicon.svg", d / "favicon.svg")


def generate_flutter():
    print("\n[Flutter Assets]")
    d = OUT / "flutter_assets"
    d.mkdir(exist_ok=True)
    svg_to_png(BASE / "ios/AppIcon.appiconset/icon.svg", d / "logo_512.png", 512)
    svg_to_png(BASE / "ios/AppIcon.appiconset/icon.svg", d / "logo_1024.png", 1024)
    import shutil
    shutil.copy(BASE / "web/favicon.svg", d / "logo.svg")


if __name__ == "__main__":
    print("=" * 50)
    print("OpenDPN Icon Generator")
    print("=" * 50)
    generate_android()
    generate_ios()
    generate_macos()
    generate_windows()
    generate_web()
    generate_flutter()
    print("\n" + "=" * 50)
    print(f"Done! Output: {OUT.absolute()}")
    print("=" * 50)
