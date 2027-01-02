const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {DatabaseSync} = require('node:sqlite');
const lookup = require('../src/server/favicons.cjs');

for (const gecko of [true,false]) {
  test((gecko?'Gecko':'Chromium')+' reads committed icons, preserves ordering and isolates origins', t=>{
    const dir = fs.mkdtempSync(path.join(os.tmpdir(),'tocanix-qa-'));
    const file = path.join(dir,'test.sqlite');
    const db = new DatabaseSync(file);
    t.after(()=>{db.close();fs.rmSync(dir,{recursive:true,force:true});});
    db.exec('PRAGMA journal_mode=WAL; PRAGMA locking_mode=EXCLUSIVE;');
    if (gecko) {
      db.exec(`CREATE TABLE moz_pages_w_icons (id INTEGER, page_url TEXT);
        CREATE TABLE moz_icons_to_pages (page_id INTEGER, icon_id INTEGER);
        CREATE TABLE moz_icons (id INTEGER, width INTEGER, data BLOB, root INTEGER, icon_url TEXT);
        INSERT INTO moz_pages_w_icons VALUES (1,'https://a.test/x');
        INSERT INTO moz_icons_to_pages VALUES (1,1),(1,2);
        INSERT INTO moz_icons VALUES (1,16,X'01',0,''),(2,32,X'02',0,''),(3,32,X'03',1,'https://b.test/favicon.ico');`);
    } else {
      db.exec(`CREATE TABLE icon_mapping (page_url TEXT, icon_id INTEGER);
        CREATE TABLE favicon_bitmaps (icon_id INTEGER, width INTEGER, image_data BLOB);
        INSERT INTO icon_mapping VALUES ('https://a.test/x',1);
        INSERT INTO favicon_bitmaps VALUES (1,16,X'01'),(1,32,X'02');`);
    }
    assert.deepEqual(lookup({gecko,file,urls:[
      'https://a.test/x#here','https://a.test.evil/x','https://b.test/x','https://a.test/x','about:blank'
    ]}),['Ag==',null,gecko?'Aw==':null,'Ag==',null]);
  });
}
