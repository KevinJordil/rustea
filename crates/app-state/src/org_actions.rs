use app_base::orgs::{Org, Orgs};
use gpui_kit::Context;

use crate::app_state::{AppEvent, AppState};

/// What the window does for an org: show it, or leave it after Microsoft refused its sign-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrgRequest {
    /// Show `org`, then open `open_conversation` once that org knows it.
    Show {
        org: Org,
        open_conversation: Option<String>,
    },
    /// Go back to the home org, stop the refused guest org and say so.
    Refused(String),
    /// The guest org removed the account: close it if it is open, and drop it from the list.
    Gone(String),
    /// An org answers a ring: the call another org holds ends first, as an answer ends the
    /// running call within one org.
    HangUpElsewhere,
    /// The hidden orgs changed in this state; the account has one list, which the home org holds
    /// and every loaded org receives.
    HiddenChanged,
}

impl AppState {
    /// Takes the account's current org list; the hidden orgs stay hidden unless they left it.
    pub fn take_org_list(&mut self, mut list: Vec<Org>) -> bool {
        list.retain(|org| !self.gone_orgs.contains(&org.id));
        if !self.orgs.replace_list(list) {
            return false;
        }
        if self.shown {
            self.save_orgs(&self.orgs);
        }
        true
    }

    /// Drops a guest org that removed the account, now and from every later org list.
    pub fn drop_gone_org(&mut self, org_id: &str, cx: &mut Context<Self>) {
        self.gone_orgs.insert(org_id.to_owned());
        self.org_sign_in.remove(org_id);
        self.org_unread.remove(org_id);
        if self.take_org_list(self.orgs.list.clone()) {
            self.apply_recording_rights();
            cx.emit(AppEvent::Status);
        }
    }

    /// The guest org removed the account. The window closes the org if it is open first, so its
    /// own state never loses its org while it is still shown.
    pub(crate) fn org_gone(&mut self, org_id: &str, cx: &mut Context<Self>) {
        cx.emit(AppEvent::Org(OrgRequest::Gone(org_id.to_owned())));
        if !self.orgs.active_guest().is_some_and(|org| org.id == org_id) {
            self.drop_gone_org(org_id, cx);
        }
    }

    /// The org this state holds: its guest org, else the home org.
    pub fn org(&self) -> Option<&Org> {
        self.orgs.current()
    }

    /// A guest org has no calendar for the account, like in Teams.
    pub fn calendar_available(&self) -> bool {
        self.orgs.active_guest().is_none() && self.mode.capabilities().calendar()
    }

    /// Orgs to offer in the account menu; hidden orgs are left out, and a single org needs no
    /// switcher, like Teams.
    pub fn switchable_orgs(&self) -> Vec<Org> {
        let shown: Vec<Org> = self
            .orgs
            .list
            .iter()
            .filter(|org| !self.orgs.is_hidden(org))
            .cloned()
            .collect();
        if shown.len() > 1 { shown } else { Vec::new() }
    }

    /// Every org of the account, hidden or not, for the settings page that turns them on and off.
    pub fn all_orgs(&self) -> &[Org] {
        &self.orgs.list
    }

    pub fn is_org_hidden(&self, org: &Org) -> bool {
        self.orgs.is_hidden(org)
    }

    /// The home org and the org the window shows stay on, like in Teams.
    pub fn can_hide_org(&self, org: &Org) -> bool {
        org.guest && !self.orgs.is_active(org)
    }

    /// Turns an org off or on: a hidden org leaves the account menu, its unread count and its
    /// background watch. An org that cannot be hidden is left as it is. A hidden org's watch
    /// stops now; an org shown again is watched from the next start.
    pub fn set_org_hidden(&mut self, org_id: &str, hidden: bool, cx: &mut Context<Self>) {
        let Some(org) = self.orgs.list.iter().find(|org| org.id == org_id).cloned() else {
            return;
        };
        if self.orgs.hidden.contains(&org.id) == hidden || (hidden && !self.can_hide_org(&org)) {
            return;
        }
        self.orgs.set_hidden(org_id, hidden);
        if hidden {
            self.org_unread.remove(org_id);
            self.org_sign_in.remove(org_id);
            if let Some(opener) = &self.org_opener {
                opener.stop_watch(org_id);
            }
        }
        self.save_orgs(&self.orgs);
        cx.emit(AppEvent::Org(OrgRequest::HiddenChanged));
        cx.emit(AppEvent::Status);
        cx.notify();
    }

    /// Stops the background watch of an org that was hidden from another loaded state. Only the
    /// home state holds the opener.
    pub fn stop_org_watch(&self, org_id: &str) {
        if let Some(opener) = &self.org_opener {
            opener.stop_watch(org_id);
        }
    }

    /// Chats with new messages in `org`, for the account menu; zero for this state's own org.
    pub fn org_unread_count(&self, org: &Org) -> usize {
        if self.orgs.is_active(org) || self.orgs.is_hidden(org) {
            return 0;
        }
        self.org_unread.get(&org.id).map_or(0, |chats| chats.len())
    }

    /// Teams marks an org that needs the user to sign in again with a warning sign.
    pub fn org_needs_sign_in(&self, org: &Org) -> bool {
        !self.orgs.is_active(org) && !self.orgs.is_hidden(org) && self.org_sign_in.contains(&org.id)
    }

    /// Whether any org in the switcher needs the user to sign in again.
    pub fn any_org_needs_sign_in(&self) -> bool {
        self.switchable_orgs()
            .iter()
            .any(|org| self.org_needs_sign_in(org))
    }

    /// Switches the window to `org` in place. `open_conversation` opens that chat once the org has loaded.
    pub fn switch_org(
        &mut self,
        org: &Org,
        open_conversation: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        if self.orgs.is_active(org) && open_conversation.is_none() {
            return;
        }
        cx.emit(AppEvent::Org(OrgRequest::Show {
            org: org.clone(),
            open_conversation: open_conversation.map(str::to_owned),
        }));
    }

    /// The banner's way out of a guest org that cannot connect, e.g. a sign-in the user cannot finish.
    pub fn leave_guest_org(&mut self, cx: &mut Context<Self>) {
        if self.orgs.active_guest().is_none() {
            return;
        }
        if let Some(home) = self.orgs.list.iter().find(|org| !org.guest).cloned() {
            self.switch_org(&home, None, cx);
        }
    }

    /// Microsoft refused the open guest org's tokens (e.g. MFA there) and its sign-in did not bring new ones,
    /// or cannot be shown, so the window goes back to the home org and says so.
    /// A running call is not cut: the backend repeats the event, and the window leaves once the call ended.
    pub(crate) fn leave_refused_guest_org(&mut self, tenant_id: &str, cx: &mut Context<Self>) {
        if self.in_call() {
            return;
        }
        cx.emit(AppEvent::Org(OrgRequest::Refused(tenant_id.to_owned())));
    }

    /// Told by the home org once it shows again after [`AppState::leave_refused_guest_org`]; the
    /// org stays marked until it works again.
    pub fn announce_refused_org(&mut self, tenant_id: &str, cx: &mut Context<Self>) {
        self.org_sign_in.insert(tenant_id.to_owned());
        let Some(org) = self.orgs.list.iter().find(|org| org.id == tenant_id) else {
            return;
        };
        // Only Linux and macOS open the guest org's own sign-in before leaving it.
        let key = if cfg!(any(target_os = "linux", target_os = "macos")) {
            "notice.refused_org"
        } else {
            "notice.refused_org_no_sign_in"
        };
        let text = app_base::ui_locale::tr(key).replace("%{name}", &org.name);
        self.raise_notice(text, None, cx);
        cx.emit(AppEvent::Status);
    }

    /// Marks this state as the one the window shows, and remembers its org for the next start.
    pub fn set_shown(&mut self, shown: bool) {
        self.shown = shown;
        if shown {
            // Another org may have changed the shared pauses while this one was hidden.
            self.weekly_pause = crate::notify::pause::WeeklyPause::load(&self.store);
            self.notifications_paused_until = crate::notify::pause::load(&self.store);
            self.save_orgs(&self.orgs);
        }
    }

    fn save_orgs(&self, orgs: &Orgs) -> bool {
        if self.mode.demo {
            return false;
        }
        let saved = Orgs::path(&self.account).map(|path| orgs.save(&path));
        if let Some(Err(error)) = &saved {
            crate::diagnostics::record(format!(
                "orgs: {} not saved: {error}",
                app_base::orgs::ORGS_FILE
            ));
        }
        matches!(saved, Some(Ok(())))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui_kit::{AppContext as _, TestAppContext};
    use store::Store;

    use crate::app_state::{AppState, Mode};
    use crate::backend::BackendEvent;

    const GUEST: &str = "11111111-2222-3333-4444-555555555555";

    #[gpui_kit::test]
    fn a_guest_org_that_removed_the_account_leaves_the_list_for_good(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let store = Arc::new(Store::open_in_memory().unwrap());
        // Demo mode: the state must not save the org list over the developer's own.
        let mode = Mode {
            demo: true,
            ..Mode::default()
        };
        let app = cx.update(|cx| cx.new(|_| AppState::new(store, mode)));
        cx.update(|cx| {
            app.update(cx, |state, cx| {
                let org = |id: &str, guest| app_base::orgs::Org {
                    id: id.into(),
                    name: id.into(),
                    guest,
                    member: false,
                };
                let list = vec![org("home", false), org(GUEST, true)];
                state.orgs.list = list.clone();
                state.org_sign_in.insert(GUEST.into());
                state
                    .org_unread
                    .entry(GUEST.into())
                    .or_default()
                    .insert("chat".into());
                state.apply(BackendEvent::OrgGone(GUEST.into()), cx);
                assert_eq!(state.orgs.list, [org("home", false)]);
                assert!(state.org_sign_in.is_empty());
                assert!(state.org_unread.is_empty());
                // The next org list of a start still names it, as Teams does.
                assert!(!state.take_org_list(list.clone()));
                assert_eq!(state.orgs.list, [org("home", false)]);
                // The open guest org keeps its own org until the window has closed it.
                state.gone_orgs.clear();
                state.take_org_list(list.clone());
                state.orgs.activate(&list[1]);
                state.apply(BackendEvent::OrgGone(GUEST.into()), cx);
                assert_eq!(state.orgs.list, list);
                assert_eq!(state.org().map(|org| org.id.as_str()), Some(GUEST));
            })
        });
    }

    #[gpui_kit::test]
    fn an_org_that_refuses_its_session_is_marked_until_it_works_again(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let store = Arc::new(Store::open_in_memory().unwrap());
        let app = cx.update(|cx| cx.new(|_| AppState::new(store, Mode::default())));
        cx.update(|cx| {
            app.update(cx, |state, cx| {
                let org = |id: &str, guest| app_base::orgs::Org {
                    id: id.into(),
                    name: id.into(),
                    guest,
                    member: false,
                };
                state.orgs.list = vec![org("home", false), org(GUEST, true)];
                let guest = state.orgs.list[1].clone();
                assert!(!state.any_org_needs_sign_in());
                state.apply(
                    BackendEvent::OrgSignIn {
                        org_id: GUEST.into(),
                        needed: true,
                    },
                    cx,
                );
                assert!(state.org_needs_sign_in(&guest));
                assert!(state.any_org_needs_sign_in());
                state.apply(
                    BackendEvent::OrgSignIn {
                        org_id: GUEST.into(),
                        needed: false,
                    },
                    cx,
                );
                assert!(!state.any_org_needs_sign_in());
                // A guest org left because its sign-in was refused counts too.
                state.announce_refused_org(GUEST, cx);
                assert!(state.org_needs_sign_in(&guest));
                // The open org is never marked.
                state.orgs.active = Some(GUEST.into());
                assert!(!state.org_needs_sign_in(&guest));
            })
        });
    }

    #[gpui_kit::test]
    fn a_hidden_org_leaves_the_menu_the_counts_and_the_sign_in_warning(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let store = Arc::new(Store::open_in_memory().unwrap());
        let mode = Mode {
            demo: true,
            ..Mode::default()
        };
        let app = cx.update(|cx| cx.new(|_| AppState::new(store, mode)));
        cx.update(|cx| {
            app.update(cx, |state, cx| {
                let org = |id: &str, guest| app_base::orgs::Org {
                    id: id.into(),
                    name: id.into(),
                    guest,
                    member: false,
                };
                let other = "99999999-2222-3333-4444-555555555555";
                state.orgs.list = vec![org("home", false), org(GUEST, true), org(other, true)];
                let (home, guest) = (state.orgs.list[0].clone(), state.orgs.list[1].clone());
                state.org_sign_in.insert(GUEST.into());
                state
                    .org_unread
                    .entry(GUEST.into())
                    .or_default()
                    .insert("chat".into());
                assert_eq!(state.switchable_orgs().len(), 3);
                assert_eq!(state.org_unread_count(&guest), 1);
                assert!(state.any_org_needs_sign_in());

                state.set_org_hidden(GUEST, true, cx);
                assert!(state.is_org_hidden(&guest));
                assert_eq!(state.switchable_orgs(), [home.clone(), org(other, true)]);
                assert_eq!(state.all_orgs().len(), 3);
                assert_eq!(state.org_unread_count(&guest), 0);
                assert!(!state.any_org_needs_sign_in());

                // The home org and the open org cannot be hidden.
                assert!(!state.can_hide_org(&home));
                state.set_org_hidden("home", true, cx);
                assert!(!state.is_org_hidden(&home));
                state.orgs.activate(&org(other, true));
                assert!(!state.can_hide_org(&org(other, true)));
                state.set_org_hidden(other, true, cx);
                assert!(!state.is_org_hidden(&org(other, true)));

                // The hidden org stays hidden when the account's list is read again.
                state.take_org_list(vec![home.clone(), guest.clone(), org(other, true)]);
                assert!(state.is_org_hidden(&guest));
                // It is dropped from the hidden list when it leaves the account.
                state.take_org_list(vec![home.clone(), org(other, true)]);
                assert!(state.orgs.hidden.is_empty());

                state.take_org_list(vec![home.clone(), guest.clone(), org(other, true)]);
                state.set_org_hidden(GUEST, true, cx);
                // The org the window shows is never hidden, so it stays in the menu.
                state.orgs.activate(&guest);
                assert!(!state.is_org_hidden(&guest));
                assert!(state.switchable_orgs().contains(&guest));
                state.orgs.activate(&home);
                // A state given the account's hidden list keeps it through a list refresh.
                let mut second = state.orgs.clone();
                second.hidden = state.orgs.hidden.clone();
                assert!(!second.replace_list(state.orgs.list.clone()));
                assert_eq!(second.hidden, state.orgs.hidden);
                state.set_org_hidden(GUEST, false, cx);
                assert!(!state.is_org_hidden(&guest));
                assert_eq!(state.switchable_orgs().len(), 3);
            })
        });
    }
}
