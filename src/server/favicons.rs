//! One bounded cache lookup for the visible tab strip. Only the server has
//! access to profile data. Never send a database path or raw file to the UI.
use super::*;

fn raster(encoded: &str) -> Option<Vec<u8>> {
    if encoded.len() > 350_000 {
        return None;
    }
    let bytes = STANDARD.decode(encoded).ok()?;
    let mut reader =
        image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(1024);
    limits.max_image_height = Some(1024);
    limits.max_alloc = Some(8 * 1024 * 1024);
    reader.limits(limits);
    let im = reader
        .decode()
        .ok()?
        .resize_exact(32, 32, image::imageops::FilterType::Lanczos3)
        .into_rgba8();
    im.pixels().any(|p| p[3] > 0).then(|| im.into_raw())
}

pub fn lookup(p: &Profile, urls: Vec<String>) -> Result<Vec<Option<Vec<u8>>>> {
    ensure!(!p.external && urls.len() <= 24 && p.live(), l::no_tab());
    p.validate()?;
    let tabs = list_tabs(p, None)?;
    let mut results = vec![None; urls.len()];
    let allowed: Vec<_> = urls
        .iter()
        .enumerate()
        .filter(|(_, url)| {
            url.len() <= 8192 && address(url).is_ok() && tabs.iter().any(|t| t.url == **url)
        })
        .collect();
    if allowed.is_empty() {
        return Ok(results);
    }
    let batch: Vec<_> = allowed.iter().map(|(_, url)| *url).collect();
    if let Ok(icons) = cached(p, &batch) {
        for ((i, _), encoded) in allowed.iter().zip(icons) {
            results[*i] = encoded.as_deref().and_then(raster);
        }
    }
    // Chromium can defer writing its cache. Ask the existing pages in one
    // batch, without selecting tabs or opening another browser context.
    if p.engine != Engine::Camoufox {
        let missing: Vec<_> = allowed
            .into_iter()
            .filter(|(i, _)| results[*i].is_none())
            .collect();
        let urls: Vec<_> = missing.iter().map(|(_, url)| *url).collect();
        if !urls.is_empty()
            && let Ok(reply) = rpc(p, "favicons", json!({"urls":urls}))
            && let Some(icons) = reply["icons"].as_array()
        {
            for ((i, _), encoded) in missing.into_iter().zip(icons) {
                results[i] = encoded.as_str().and_then(raster);
            }
        }
    }
    Ok(results)
}

fn cached(p: &Profile, batch: &[&String]) -> Result<Vec<Option<String>>> {
    let dir = root().join("data").join(&p.id).join(p.engine.label());
    let gecko = matches!(p.engine, Engine::Camoufox | Engine::Firefox);
    let file = if gecko {
        dir.join("favicons.sqlite")
    } else {
        let options = p.engine.options(&p.flags)?;
        dir.join(options["profile-directory"].as_str().unwrap_or("Default"))
            .join("Favicons")
    };
    if !file.is_file() {
        return Ok(vec![]);
    }
    let mut node = Command::new(bin("node")?)
        .args(["-e", include_str!("favicons.cjs")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    serde_json::to_writer(
        node.stdin.take().unwrap(),
        &json!({"file":file,"gecko":gecko,"urls":batch}),
    )?;
    let out = node.wait_with_output()?;
    ensure!(out.status.success(), l::no_image());
    Ok(serde_json::from_slice(&out.stdout)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_broken_oversized_and_transparent_icons() {
        assert!(raster("invalid").is_none());
        for (width, alpha, ok) in [(1025, 255, false), (32, 0, false), (16, 255, true)] {
            let im = image::RgbaImage::from_pixel(width, 16, image::Rgba([30, 55, 220, alpha]));
            let mut png = std::io::Cursor::new(Vec::new());
            im.write_to(&mut png, image::ImageFormat::Png).unwrap();
            let icon = raster(&STANDARD.encode(png.into_inner()));
            assert_eq!(icon.map(|i| i.len()), ok.then_some(4096));
        }
    }
}
