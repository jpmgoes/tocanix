//! A standalone new-tab page for local Camoufox profiles. Never modify a
//! website, adopted popup or external CLI tab. Links stay in the data folder.
use super::*;

#[derive(serde::Deserialize, serde::Serialize)]
struct Link {
    title: String,
    url: String,
    #[serde(default)]
    icon: String,
}

fn parse(data: &[u8]) -> Vec<Link> {
    let mut links = serde_json::from_slice::<Vec<Link>>(data).unwrap_or_default();
    links.retain(|l| {
        !l.title.trim().is_empty()
            && l.title.chars().count() <= 80
            && !l.title.contains(char::is_control)
            && (l.url.starts_with("https://") || l.url.starts_with("http://"))
            && address(&l.url).is_ok()
    });
    for link in &mut links {
        if link.icon.len() > 45000 || !link.icon.starts_with("iVBORw0KGgo") {
            link.icon.clear();
        }
    }
    links
}

pub(super) fn show(p: &Profile, tab: Option<&str>) -> Result<()> {
    if p.engine != Engine::Camoufox
        || p.external
        || !p.id.starts_with("cf-")
        || p.id.len() != 19
        || !p.id[3..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Ok(());
    }
    let path = root().join("data").join(&p.id).join("shortcuts.json");
    let links = parse(&read_links(&path)?);
    if links.is_empty() && p.mode == Mode::Window {
        return Ok(());
    }
    let data = json!({"links": links, "name": p.name, "title": l::tab_new(), "language": l::current().code(), "addLabel":l::shortcut_add()});
    let expression = format!("({})({data})", include_str!("new-tab.js"));
    request(p, "eval", json!({"expression":expression}), tab)?;
    Ok(())
}

// Fresh profiles have no shortcuts file until their first save.
fn read_links(path: &Path) -> Result<Vec<u8>> {
    match fs::metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(b"[]".to_vec()),
        Ok(m) if m.is_file() && m.len() <= 512 * 1024 => Ok(fs::read(path)?),
        _ => bail!(l::shortcut_failed()),
    }
}

fn append(path: &Path, title: &str, url: &str) -> Result<()> {
    let title = title.trim();
    ensure!(
        !title.is_empty() && title.chars().count() <= 80 && !title.contains(char::is_control),
        l::shortcut_invalid()
    );
    let url = address(url)?;
    ensure!(
        url != "about:blank" && url.len() <= 8192,
        l::address_invalid()
    );
    let bytes = read_links(path)?;
    let mut links: Vec<Link> = serde_json::from_slice(&bytes)?;
    ensure!(parse(&bytes).len() == links.len(), l::shortcut_failed());
    ensure!(
        !links
            .iter()
            .any(|l| address(&l.url).ok().as_ref() == Some(&url)),
        l::shortcut_duplicate()
    );
    links.push(Link {
        title: title.to_owned(),
        url,
        icon: String::new(),
    });
    let data = serde_json::to_vec_pretty(&links)?;
    ensure!(data.len() <= 512 * 1024, l::shortcut_failed());
    let temp = path.with_file_name(format!("{}.tmp", Uuid::new_v4()));
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&temp)?;
    out.write_all(&data)?;
    out.sync_all()?;
    fs::rename(temp, path)?;
    Ok(())
}

pub(super) fn update(p: &Profile, tab: Option<&str>, params: Value) -> Result<()> {
    ensure!(
        p.engine == Engine::Camoufox && !p.external,
        l::shortcut_failed()
    );
    p.validate()?;
    ensure!(
        list_tabs(p, tab)?.iter().any(|t| t.active
            && t.url == "about:blank"
            && t.title == l::shortcut_add()
            && t.tab.as_deref() == tab),
        l::tab_gone()
    );
    if params["save"] == true {
        let _guard = Library::lock()?;
        ensure!(
            Library::read()?
                .profiles
                .iter()
                .any(|v| v.id == p.id && v.engine == p.engine),
            l::profile_changed()
        );
        let path = root().join("data").join(&p.id).join("shortcuts.json");
        append(
            &path,
            params["title"].as_str().unwrap_or_default(),
            params["url"].as_str().unwrap_or_default(),
        )?;
    }
    show(p, tab)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saves_once_and_isolates_profiles() {
        let folder = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::create_dir(&folder).unwrap();
        let file = folder.join("first.json");
        let other = folder.join("second.json");
        assert_eq!(read_links(&file).unwrap(), b"[]");
        assert!(!file.exists());
        fs::write(&other, "[]").unwrap();
        for invalid in [
            "",
            "about:blank",
            "file:///tmp/foo",
            "https://user@example.org",
        ] {
            assert!(append(&file, "Name", invalid).is_err());
        }
        assert!(append(&file, " ", "example.org").is_err());
        append(&file, "Name", "example.org").unwrap();
        assert!(append(&file, "Dupe", "https://example.org/").is_err());
        let saved = parse(&fs::read(file).unwrap());
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].url, "https://example.org/");
        assert_eq!(fs::read_to_string(other).unwrap(), "[]");
        fs::remove_dir_all(folder).unwrap();
    }
    #[test]
    fn keep_order_and_deep_links() {
        let links = parse(br#"[{"title":"Inbox","url":"https://example.org/a?q=2#r"},{"title":"LAN","url":"http://example.test:8080/"}]"#);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].url, "https://example.org/a?q=2#r");
        assert_eq!(links[1].title, "LAN");
    }
    #[test]
    fn reject_unsafe_and_broken_links() {
        assert!(parse(br#"[{"title":"bad","url":"javascript:alert(1)"},{"title":"bad","url":"https://user@example.org/"},{"title":" ","url":"http://example.org/"},{"title":"bad","url":"file:///tmp/x"}]"#).is_empty());
        assert!(parse(b"bad").is_empty());
    }
}
