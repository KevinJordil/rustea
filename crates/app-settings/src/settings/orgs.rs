//! The account's organizations in Settings > General: which ones the account menu offers, and
//! how to leave a guest org. Like Teams' "Accounts and orgs".

use app_base::orgs::Org;
use app_base::ui_locale::tr_with;
use gpui_kit::component::{
    WindowExt as _,
    button::{Button, ButtonVariants as _},
    dialog::DialogFooter,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app_state::AppState;
use crate::i18n::tr;
use crate::theme;
use crate::views::settings_rows::{caption, row, switch, text_button, titled};

/// Where a guest user ends their access to an org; Teams has no call for it.
const LEAVE_URL: &str = "https://myaccount.microsoft.com/organizations";
const DISABLED_OPACITY: f32 = 0.4;

/// Why an org's switch cannot be turned off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Locked {
    Home,
    Open,
}

/// What one org's row shows and offers.
#[derive(Clone, Debug, PartialEq, Eq)]
struct OrgRow {
    org: Org,
    shown: bool,
    locked: Option<Locked>,
    can_leave: bool,
}

/// A guest of the org, not a member of it (a member org is not the home one but has no guest label).
fn is_guest(org: &Org) -> bool {
    org.guest && !org.member
}

impl OrgRow {
    fn new(org: &Org, hidden: bool, can_hide: bool) -> OrgRow {
        OrgRow {
            org: org.clone(),
            shown: !hidden,
            locked: match (can_hide, org.guest) {
                (true, _) => None,
                (false, true) => Some(Locked::Open),
                (false, false) => Some(Locked::Home),
            },
            can_leave: is_guest(org),
        }
    }
}

fn org_rows(state: &AppState) -> Vec<OrgRow> {
    state
        .all_orgs()
        .iter()
        .map(|org| OrgRow::new(org, state.is_org_hidden(org), state.can_hide_org(org)))
        .collect()
}

/// The section is for accounts with more than one org, as the account menu is.
pub fn render(app: &Entity<AppState>, cx: &App) -> Vec<AnyElement> {
    let state = app.read(cx);
    if state.all_orgs().len() < 2 {
        return Vec::new();
    }
    let mut elements = vec![caption(tr("settings.caption.organizations")).into_any_element()];
    elements.extend(
        org_rows(state)
            .into_iter()
            .map(|org_row| org_element(app, org_row)),
    );
    elements
}

fn org_element(app: &Entity<AppState>, org_row: OrgRow) -> AnyElement {
    let OrgRow {
        org,
        shown,
        locked,
        can_leave,
    } = org_row;
    let name = if is_guest(&org) {
        tr_with("status_menu.guest_org", &[("name", &org.name)])
    } else {
        org.name.clone()
    };
    let detail = match locked {
        Some(Locked::Home) => tr("settings.orgs.always_shown"),
        Some(Locked::Open) => tr("settings.orgs.open_now"),
        None => String::new(),
    };
    let switch_id = format!("settings-org-show-{}", org.id);
    let toggle = div()
        .id(SharedString::from(switch_id))
        .flex_none()
        .child(switch(shown))
        .map(|toggle| match locked {
            Some(_) => toggle.opacity(DISABLED_OPACITY),
            None => {
                let (app, org_id) = (app.clone(), org.id.clone());
                toggle.cursor_pointer().on_click(move |_, _, cx| {
                    app.update(cx, |state, cx| state.set_org_hidden(&org_id, shown, cx))
                })
            }
        });
    row()
        .child(titled(name, detail, theme::text_muted()))
        .when(can_leave, |row| {
            let (app, org) = (app.clone(), org.clone());
            row.child(
                text_button(
                    SharedString::from(format!("settings-org-leave-{}", org.id)),
                    tr("common.leave"),
                )
                .on_click(move |_, window, cx| confirm_leave(&app, &org, window, cx)),
            )
        })
        .child(toggle)
        .into_any_element()
}

/// Leaving happens at Microsoft: the dialog says so, then the org is hidden here and the page
/// that ends the access opens.
fn confirm_leave(app: &Entity<AppState>, org: &Org, window: &mut Window, cx: &mut App) {
    let args = [("org", org.name.as_str())];
    let (title, body) = (
        tr_with("settings.orgs.leave_title", &args),
        tr_with("settings.orgs.leave_body", &args),
    );
    let (app, org) = (app.clone(), org.clone());
    window.open_alert_dialog(cx, move |alert, _, _| {
        let (app, org) = (app.clone(), org.clone());
        let cancel = Button::new("settings-org-leave-cancel")
            .label(tr("common.cancel"))
            .on_click(|_, window, cx| window.close_dialog(cx));
        let leave = Button::new("settings-org-leave-confirm")
            .label(tr("settings.orgs.leave_confirm"))
            .danger()
            .on_click(move |_, window, cx| {
                window.close_dialog(cx);
                leave(&app, &org, cx);
            });
        alert
            .title(title.clone())
            .description(body.clone())
            .footer(DialogFooter::new().child(cancel).child(leave))
            .on_ok(|_, _, _| false)
    });
}

/// Hides the org, going home first if the window shows it, and opens Microsoft's page.
fn leave(app: &Entity<AppState>, org: &Org, cx: &mut App) {
    hide_leaving(app, org, cx);
    let store = app.read(cx).store.clone();
    crate::external_browser::open_url(cx, &store, LEAVE_URL);
}

/// The part of leaving that happens here: the window goes home if it shows `org`, then the org
/// is hidden.
pub fn hide_leaving(app: &Entity<AppState>, org: &Org, cx: &mut App) {
    let home = app
        .read(cx)
        .orgs
        .is_active(org)
        .then(|| {
            let home_org = app
                .read(cx)
                .all_orgs()
                .iter()
                .find(|org| !org.guest)?
                .clone();
            let home = app_widgets::views::app_hooks::loaded_orgs(cx)
                .into_iter()
                .next()?;
            Some((home, home_org))
        })
        .flatten();
    if let Some((home, home_org)) = home {
        // The window goes home; the home org's state holds the account's hidden list and is
        // not showing the org, so it accepts the change at once.
        app.update(cx, |state, cx| state.switch_org(&home_org, None, cx));
        home.update(cx, |state, cx| state.set_org_hidden(&org.id, true, cx));
    } else {
        // Not shown, or no home to go to: hide on this state, which refuses what it must.
        app.update(cx, |state, cx| state.set_org_hidden(&org.id, true, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::{Locked, Org, OrgRow};

    fn member_org() -> Org {
        Org {
            member: true,
            ..org(true)
        }
    }

    #[test]
    fn a_member_org_is_not_a_guest_org_and_cannot_be_left_but_can_be_hidden() {
        let org = member_org();
        assert!(!super::is_guest(&org));
        let row = OrgRow::new(&org, false, true);
        assert!(!row.can_leave);
        assert_eq!(row.locked, None);
    }

    fn org(guest: bool) -> Org {
        Org {
            id: "tenant".into(),
            name: "Fabrikam".into(),
            guest,
            member: false,
        }
    }

    #[test]
    fn the_home_org_is_locked_and_cannot_be_left() {
        let row = OrgRow::new(&org(false), false, false);
        assert!(row.shown);
        assert_eq!(row.locked, Some(Locked::Home));
        assert!(!row.can_leave);
    }

    #[test]
    fn the_open_guest_org_is_locked_but_can_be_left() {
        let row = OrgRow::new(&org(true), false, false);
        assert_eq!(row.locked, Some(Locked::Open));
        assert!(row.can_leave);
    }

    #[test]
    fn another_guest_org_can_be_turned_off_and_left() {
        let row = OrgRow::new(&org(true), true, true);
        assert!(!row.shown);
        assert_eq!(row.locked, None);
        assert!(row.can_leave);
    }
}
