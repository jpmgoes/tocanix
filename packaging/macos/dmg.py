"""Build a drag-to-Applications installer without scripting the user's Finder."""
from pathlib import Path
import hashlib
import platform
import tempfile
import subprocess
import dmgbuild

app = Path('target/installer-app.path').read_text().strip()
version = subprocess.check_output([f'{app}/Contents/MacOS/tocanix', '--version'], text=True).strip()
name = f'Tocanix-{version}-macOS-{platform.machine()}'
image = Path(app).parent / f'{name}.dmg'
dmgbuild.build_dmg(
    str(image), 'Tocanix',
    settings={
        'files': [app],
        'symlinks': {'Applications': '/Applications'},
        'icon': f'{app}/Contents/Resources/Tocanix.icns',
        'window_rect': ((160, 150), (680, 422)),
        'icon_size': 116,
        'text_size': 14,
        'icon_locations': {
            'Tocanix.app': (174, 192),
            'Applications': (506, 192),
            # Keep metadata below the artwork when Finder shows hidden files.
            '.background.tiff': (174, 540),
            '.VolumeIcon.icns': (506, 540),
        },
        'background': 'target/sky.png',
        'format': 'ULFO',
        'filesystem': 'HFS+',
    },
)
subprocess.run(['hdiutil', 'verify', str(image)], check=True)
# Check the actual volume. Setting Finder metadata after signing can invalidate a bundle.
with tempfile.TemporaryDirectory(prefix='tn-dmg-') as mount:
    subprocess.run(['hdiutil', 'attach', '-noautoopen', '-nobrowse', '-mountpoint', mount, str(image)], check=True)
    try:
        root = Path(mount)
        if (root / 'Applications').readlink() != Path('/Applications'):
            raise RuntimeError('Applications shortcut missing')
        bundle = root / 'Tocanix.app'
        subprocess.run(['codesign', '--verify', '--deep', '--strict', str(bundle)], check=True)
        actual = subprocess.check_output([bundle / 'Contents/MacOS/tocanix', '--version'], text=True)
        if actual.strip() != version:
            raise RuntimeError('Unexpected version on mounted volume')
    finally:
        subprocess.run(['hdiutil', 'detach', mount], check=True)
dest = Path('dist') / image.name
dest.parent.mkdir(exist_ok=True)
image.replace(dest)
with dest.open('rb') as stream:
    digest = hashlib.file_digest(stream, 'sha256').hexdigest()
dest.with_suffix('.dmg.sha256').write_text(f'{digest}  {dest.name}\n')
print(dest)
