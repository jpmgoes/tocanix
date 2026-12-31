//! Store indices, never copies of profiles or UI elements. The library and
//! running sessions change much less frequently than animation frames.
use super::{HashSet, Profile};

pub struct ProfileRows {
    pub query: String,
    pub filter: usize,
    pub indices: Vec<usize>,
}
impl ProfileRows {
    pub fn new(saved: &[Profile], active: &[Profile], filter: usize, query: &str) -> Self {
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
                query.is_empty()
                    || format!(
                        "{} {} {} {} {}",
                        p.name,
                        p.engine.display(),
                        p.id,
                        p.labels().join(" "),
                        p.note
                    )
                    .to_lowercase()
                    .contains(query)
            })
            .map(|(i, _)| i)
            .collect();
        Self {
            query: query.to_owned(),
            filter,
            indices,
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
        let ids = |filter, query| ProfileRows::new(&profiles, &active, filter, query).indices;
        assert_eq!(ids(0, "").len(), 10001);
        assert_eq!(ids(0, "infra"), [9999]);
        assert_eq!(ids(1, ""), [73, 10001]);
        assert_eq!(ids(2, "terminal"), [10001]);
        assert!(ids(1, "infra").is_empty());
    }
}
