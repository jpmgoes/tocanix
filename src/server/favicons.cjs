// Read the browser's own favicon cache, including uncheckpointed Gecko pages.
// Never contact a website or a third-party icon service from the desktop.
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const {DatabaseSync} = require('node:sqlite');

function readIcons({file, gecko, urls}) {
  // Gecko holds an exclusive SQLite lock. Query a private copy-on-write
  // snapshot so SQLite cannot write a lock file into the running profile.
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'tocanix-icons-'));
  const dest = path.join(tmp, 'icons');
  let db;
  try {
    for (const suffix of ['', '-wal']) {
      const src = file + suffix;
      const stat = fs.lstatSync(src, {throwIfNoEntry:false});
      if (!stat && suffix) continue;
      if (!stat?.isFile() || stat.size > 128 * 1024 * 1024) return [];
      fs.copyFileSync(src, dest + suffix, fs.constants.COPYFILE_FICLONE);
    }
    db = new DatabaseSync(dest, {readOnly:true});
    db.exec('PRAGMA trusted_schema=OFF; PRAGMA query_only=ON');
    const sql = gecko ?
      `SELECT i.data AS png, i.width AS size FROM moz_pages_w_icons p
       JOIN moz_icons_to_pages m ON m.page_id=p.id JOIN moz_icons i ON i.id=m.icon_id
       WHERE p.page_url=? AND length(i.data) BETWEEN 1 AND 262144 AND i.width BETWEEN 1 AND 1024` :
      `SELECT b.image_data AS png, b.width AS size FROM icon_mapping m
       JOIN favicon_bitmaps b ON b.icon_id=m.icon_id
       WHERE m.page_url=? AND length(b.image_data) BETWEEN 1 AND 262144 AND b.width BETWEEN 1 AND 1024`;
    const page = db.prepare(sql+' ORDER BY size>=32 DESC, abs(size-32), 2 DESC LIMIT 1');
    const root = gecko && db.prepare(`SELECT data AS png FROM moz_icons
      WHERE root=1 AND icon_url=? AND length(data) BETWEEN 1 AND 262144
      ORDER BY abs(width-32) LIMIT 1`);
    return urls.map(raw => {
      const url = new URL(raw);
      if (!['http:', 'https:'].includes(url.protocol)) return null;
      url.hash = '';
      const hit = page.get(raw) || (raw !== url.href && page.get(url.href)) ||
        (root && root.get(url.origin+'/favicon.ico'));
      return hit?.png ? Buffer.from(hit.png).toString('base64') : null;
    });
  } finally {
    try { db?.close(); } finally { fs.rmSync(tmp, {recursive:true,force:true}); }
  }
}
module.exports = readIcons;
if (require.main === module || !require.main) {
  process.umask(0o077);
  process.stdout.write(JSON.stringify(readIcons(JSON.parse(fs.readFileSync(0,'utf8')))));
}
