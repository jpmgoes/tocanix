//! Store indices, never copies of profiles or UI elements. The library and
//! running sessions change much less frequently than animation frames.
use super::{HashSet, Profile};
use std::collections::BTreeMap;

// An empty key stands for untagged profiles. Actual labels cannot be empty.
pub type Tags = BTreeMap<String, String>;
pub struct TagOption {
    pub key: String,
    pub name: String,
    pub count: usize,
}

pub fn options(saved: &[Profile], active: &[Profile], selected: &Tags) -> Vec<TagOption> {
    let mut counts = BTreeMap::new();
    let mut record = |name: String| {
        let key = name.to_lowercase();
        counts
            .entry(key.clone())
            .or_insert(TagOption {
                key,
                name,
                count: 0,
            })
            .count += 1;
    };
    for p in saved.iter().chain(active.iter().filter(|p| p.external)) {
        let names = p.labels();
        if names.is_empty() {
            record(String::new());
        }
        for name in names {
            record(name);
        }
    }
    // A CLI edit may have removed the last profile with a chosen tag.
    // Keep it available so the user can always uncheck it.
    for (key, name) in selected {
        counts.entry(key.clone()).or_insert_with(|| TagOption {
            key: key.clone(),
            name: name.clone(),
            count: 0,
        });
    }
    counts.into_values().collect()
}

fn accepts(p: &Profile, selected: &Tags) -> bool {
    if selected.is_empty() {
        return true;
    }
    let labels = p.labels();
    if labels.is_empty() {
        return selected.contains_key("");
    }
    labels
        .iter()
        .any(|name| selected.contains_key(&name.to_lowercase()))
}

pub struct ProfileRows {
    pub query: String,
    pub filter: usize,
    pub monitor: Vec<usize>,
    pub indices: Vec<usize>,
}
impl ProfileRows {
    pub fn new(
        saved: &[Profile],
        active: &[Profile],
        filter: usize,
        query: &str,
        selected: &Tags,
    ) -> Self {
        let running: HashSet<_> = if filter == 1 {
            active.iter().map(Profile::key).collect()
        } else {
            HashSet::new()
        };
        let indices = saved
            .iter()
            .chain(active)
            .enumerate()
            .filter(|(i, p)| *i < saved.len() || p.external)
            .filter(|(_, p)| match filter {
                1 => running.contains(&p.key()),
                2 => p.external,
                _ => true,
            })
            .filter(|(_, p)| {
                accepts(p, selected)
                    && (query.is_empty()
                        || format!(
                            "{} {} {} {} {}",
                            p.name,
                            p.engine.display(),
                            p.id,
                            p.labels().join(" "),
                            p.note
                        )
                        .to_lowercase()
                        .contains(query))
            })
            .map(|(i, _)| i)
            .collect();
        Self {
            query: query.to_owned(),
            filter,
            indices,
            monitor: active
                .iter()
                .enumerate()
                .filter_map(|(i, p)| accepts(p, selected).then_some(i))
                .collect(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::{Profile, ProfileRows};
    use crate::{Engine, Mode};
    #[test]
    fn filter_and_search_keep_original_indices() {
        let mut profiles: Vec<_> = (0..10_000)
            .map(|i| Profile::new(&format!("Lab {i}"), Engine::Firefox, Mode::Headless, 0))
            .collect();
        profiles[9999].tags.push("Infra".into());
        let mut ext = Profile::new("Terminal", Engine::Camoufox, Mode::Inside, 1);
        ext.external = true;
        let active = [profiles[73].clone(), ext];
        let ids = |filter, query| {
            ProfileRows::new(&profiles, &active, filter, query, &Default::default()).indices
        };
        assert_eq!(ids(0, "").len(), 10001);
        assert_eq!(ids(0, "infra"), [9999]);
        assert_eq!(ids(1, ""), [73, 10001]);
        assert_eq!(ids(2, "terminal"), [10001]);
        assert!(ids(1, "infra").is_empty());
    }

    #[test]
    fn tags_match_any_once_alongside_query_and_status() {
        let mut a = Profile::new("North", Engine::Camoufox, Mode::Inside, 1);
        a.group = "Crash".into();
        a.note = "spk".into();
        let mut b = Profile::new("South", Engine::Firefox, Mode::Inside, 1);
        b.tags = vec!["Pesquisa".into()];
        let c = Profile::new("East", Engine::Firefox, Mode::Inside, 1);
        let active = [c.clone(), b.clone()];
        let saved = [a, b, c];
        let selected = super::Tags::from([
            ("spk".into(), "SPK".into()),
            ("crash".into(), "Crash".into()),
            ("pesquisa".into(), "Pesquisa".into()),
        ]);
        let rows = |status, q| ProfileRows::new(&saved, &active, status, q, &selected);
        assert_eq!(rows(0, "").indices, [0, 1]);
        assert_eq!(rows(0, "north").indices, [0]);
        assert_eq!(rows(1, "").indices, [1]);
        assert_eq!(rows(0, "north").monitor, [1]);
        assert!(rows(2, "").indices.is_empty());
    }

    #[test]
    fn options_count_distinct_profiles_and_retain_missing_selections() {
        let mut tagged = Profile::new("A", Engine::Camoufox, Mode::Inside, 1);
        tagged.tags = vec!["SPK".into(), "spk".into()];
        let mut other = Profile::new("B", Engine::Firefox, Mode::Inside, 1);
        other.tags = vec!["spk".into()];
        let mut ext = Profile::new("C", Engine::Firefox, Mode::Inside, 1);
        ext.external = true;
        let active = [tagged.clone(), ext];
        let saved = [tagged, other];
        let selected = super::Tags::from([("".into(), "".into()), ("old".into(), "Old".into())]);
        let items = super::options(&saved, &active, &selected);
        assert_eq!(
            items
                .iter()
                .map(|o| (o.name.as_str(), o.count))
                .collect::<Vec<_>>(),
            [("", 1), ("Old", 0), ("SPK", 2)]
        );
        let rows = ProfileRows::new(&saved, &active, 0, "", &selected);
        assert_eq!(rows.indices, [saved.len() + 1]);
        assert_eq!(rows.monitor, [1]);
    }
}
