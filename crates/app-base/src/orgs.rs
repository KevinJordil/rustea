//! The organizations of the signed-in account and which one the window shows.
//!
//! Lives in its own file beside the caches, because it decides which cache to open.
//! The home tenant keeps `cache.sqlite3`; a guest tenant gets `cache-<tenant id>.sqlite3`.
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const ORGS_FILE: &str = "orgs.json";
/// Start flag that opens one chat once the app has loaded it.
pub const OPEN_CONVERSATION_FLAG: &str = "--open-conversation";
/// Start flag older versions passed when they restarted after a refused guest org; it is dropped.
pub const REFUSED_ORG_FLAG: &str = "--refused-org";
/// Start flag that opens a Teams message link at that message, the way the OS hands such a link to the app.
pub const OPEN_LINK_FLAG: &str = "--open-link";
pub const HOME_DATABASE: &str = "cache.sqlite3";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Org {
    pub id: String,
    pub name: String,
    /// Another org than the account's home org, so it needs its own tokens and cache: a tenant
    /// the account is a guest in, or a second tenant it is a member of (`member`).
    pub guest: bool,
    /// The account is a member of this other org, not a guest. It is opened, watched and cached
    /// like a guest org; only the name shown differs.
    #[serde(default)]
    pub member: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Orgs {
    /// Tenant id of the org the window shows; `None` is the home tenant.
    pub active: Option<String>,
    pub list: Vec<Org>,
    /// Tenant ids of the orgs the user turned off: they stay in `list`, but are not offered
    /// for switching, counted or watched.
    #[serde(default)]
    pub hidden: Vec<String>,
}

impl Orgs {
    pub fn path(account: &store::account::Account) -> Option<PathBuf> {
        account
            .data_local_dir()
            .map(|folder| folder.join(ORGS_FILE))
    }

    /// A missing or unreadable file is the home tenant with no known orgs.
    pub fn load(path: &Path) -> Orgs {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(path, bytes)
    }

    /// The active org when it is a guest tenant, the only case that needs its own tokens and cache.
    pub fn active_guest(&self) -> Option<&Org> {
        let active = self.active.as_deref()?;
        self.list
            .iter()
            .find(|org| org.guest && org.id == active && is_tenant_id(&org.id))
    }

    /// The org this list marks active: the open guest org, else the home org.
    pub fn current(&self) -> Option<&Org> {
        self.active_guest()
            .or_else(|| self.list.iter().find(|org| !org.guest))
    }

    pub fn is_active(&self, org: &Org) -> bool {
        match self.active_guest() {
            Some(active) => active.id == org.id,
            None => !org.guest,
        }
    }

    pub fn database_file(&self) -> String {
        match self.active_guest() {
            Some(org) => format!("cache-{}.sqlite3", org.id),
            None => HOME_DATABASE.to_owned(),
        }
    }

    /// Only guest orgs can be hidden, and never the one the window shows, even if it was turned
    /// off before it opened.
    pub fn is_hidden(&self, org: &Org) -> bool {
        org.guest && self.hidden.contains(&org.id) && !self.is_active(org)
    }

    /// Hides or shows an org. It does not check whether the org may be hidden.
    pub fn set_hidden(&mut self, org_id: &str, hidden: bool) {
        self.hidden.retain(|id| id != org_id);
        if hidden {
            self.hidden.push(org_id.to_owned());
        }
    }

    /// Takes the account's current org list; an active org that is gone falls back to home.
    /// Hidden orgs stay hidden, unless they left the list. Returns whether anything changed.
    pub fn replace_list(&mut self, list: Vec<Org>) -> bool {
        let hidden = self.hidden.len();
        self.hidden
            .retain(|id| list.iter().any(|org| org.guest && &org.id == id));
        let changed = self.list != list || self.hidden.len() != hidden;
        self.list = list;
        if self.active_guest().is_none() {
            self.active = None;
        }
        changed
    }

    pub fn activate(&mut self, org: &Org) {
        self.active = org.guest.then(|| org.id.clone());
    }
}

/// Tenant ids are GUIDs; anything else must not end up in a file name.
fn is_tenant_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|character| character.is_ascii_hexdigit() || character == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn org(id: &str, guest: bool) -> Org {
        Org {
            id: id.into(),
            name: id.into(),
            guest,
            member: false,
        }
    }

    #[test]
    fn a_guest_org_gets_its_own_cache_and_home_keeps_the_old_one() {
        let mut orgs = Orgs {
            active: None,
            list: vec![org("aaaa-01", false), org("bbbb-02", true)],
            ..Orgs::default()
        };
        assert_eq!(orgs.database_file(), "cache.sqlite3");
        assert!(orgs.is_active(&orgs.list[0].clone()));
        orgs.activate(&orgs.list[1].clone());
        assert_eq!(orgs.database_file(), "cache-bbbb-02.sqlite3");
        assert!(orgs.is_active(&orgs.list[1].clone()));
        orgs.activate(&orgs.list[0].clone());
        assert_eq!(orgs.active, None);
    }

    #[test]
    fn an_unknown_or_unsafe_active_org_is_the_home_tenant() {
        let mut orgs = Orgs {
            active: Some("../evil".into()),
            list: vec![org("../evil", true)],
            ..Orgs::default()
        };
        assert_eq!(orgs.database_file(), "cache.sqlite3");
        orgs.active = Some("bbbb-02".into());
        orgs.replace_list(vec![org("aaaa-01", false)]);
        assert_eq!(orgs.active, None);
    }

    #[test]
    fn the_current_org_is_the_open_guest_org_else_home() {
        let mut orgs = Orgs {
            active: None,
            list: vec![org("bbbb-02", true), org("aaaa-01", false)],
            ..Orgs::default()
        };
        assert_eq!(orgs.current(), Some(&org("aaaa-01", false)));
        orgs.activate(&org("bbbb-02", true));
        assert_eq!(orgs.current(), Some(&org("bbbb-02", true)));
        assert_eq!(Orgs::default().current(), None);
    }

    #[test]
    fn hidden_orgs_survive_a_list_refresh_and_drop_with_their_org() {
        let mut orgs = Orgs {
            list: vec![
                org("aaaa-01", false),
                org("bbbb-02", true),
                org("cccc-03", true),
            ],
            ..Orgs::default()
        };
        orgs.set_hidden("bbbb-02", true);
        orgs.set_hidden("cccc-03", true);
        orgs.set_hidden("cccc-03", true);
        assert_eq!(orgs.hidden, ["bbbb-02", "cccc-03"]);
        assert!(orgs.is_hidden(&org("bbbb-02", true)));
        orgs.replace_list(vec![org("aaaa-01", false), org("bbbb-02", true)]);
        assert_eq!(orgs.hidden, ["bbbb-02"]);
        orgs.set_hidden("bbbb-02", false);
        assert!(orgs.hidden.is_empty());
    }

    #[test]
    fn the_home_org_never_counts_as_hidden() {
        let mut orgs = Orgs {
            list: vec![org("aaaa-01", false), org("bbbb-02", true)],
            hidden: vec!["aaaa-01".into(), "bbbb-02".into()],
            ..Orgs::default()
        };
        assert!(!orgs.is_hidden(&org("aaaa-01", false)));
        assert!(orgs.is_hidden(&org("bbbb-02", true)));
        // A stored list that names the home org drops it with the next refresh.
        orgs.replace_list(vec![org("aaaa-01", false), org("bbbb-02", true)]);
        assert_eq!(orgs.hidden, ["bbbb-02"]);
    }

    #[test]
    fn the_active_org_never_counts_as_hidden() {
        let mut orgs = Orgs {
            list: vec![org("aaaa-01", false), org("bbbb-02", true)],
            ..Orgs::default()
        };
        orgs.set_hidden("bbbb-02", true);
        assert!(orgs.is_hidden(&org("bbbb-02", true)));
        orgs.activate(&org("bbbb-02", true));
        assert!(!orgs.is_hidden(&org("bbbb-02", true)));
    }

    #[test]
    fn an_orgs_file_without_hidden_orgs_still_loads() {
        let old = r#"{"active":null,"list":[{"id":"aaaa-01","name":"Home","guest":false}]}"#;
        let orgs: Orgs = serde_json::from_str(old).unwrap();
        assert_eq!(orgs.list.len(), 1);
        assert!(orgs.hidden.is_empty());
        let saved = serde_json::to_string(&orgs).unwrap();
        assert_eq!(serde_json::from_str::<Orgs>(&saved).unwrap(), orgs);
    }
}
