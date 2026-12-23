//! Open files and the sessions they came out of, once a session has been
//! reconnected — as whoever it was before, or as somebody else.

use std::sync::Arc;

use super::*;

use crate::editor_pane::TextFile;
use crate::files::{LocalSource, RootAccess};

/// The connection of `user` to a host nothing answers on.
fn login(user: &str) -> SessionProfile {
    SessionProfile::new("web-01", "127.0.0.1", 1, user, AuthMethod::Password)
}

/// Reconnects `session` as `user`, the way the form behind *Edit
/// connection…* does, to a host that has come up by the time this returns.
fn reconnect_as(session: &Entity<Session>, user: &str, cx: &mut VisualTestContext) {
    session.update(cx, |session, cx| {
        session.reconnect_with(login(user), SshAuth::Password(String::new()), cx);
        let source = LocalSource::new(cx.background_executor().clone());
        session.come_up_for_test(Arc::new(source), cx);
    });
}

/// Asks for `/etc/hosts` out of `session`, the way the file panel does once it
/// has read the file.
fn open_hosts(
    workspace: &Entity<Workspace>,
    session: &Entity<Session>,
    cx: &mut VisualTestContext,
) {
    workspace.update_in(cx, |workspace, window, cx| {
        let opened = OpenEditor {
            session: session.clone(),
            source: session.read(cx).files(cx).expect("the session is up"),
            origin: session.read(cx).file_origin(),
            dir: "/etc".to_owned(),
            name: "hosts".into(),
            file: TextFile::decode(b"", Charset::UTF8).expect("valid UTF-8"),
            original_bytes: Vec::new(),
            writable: false,
            root_access: RootAccess::NeedsPassword,
        };
        workspace.open_editor(&opened, window, cx);
    });
}

#[gpui::test]
fn a_file_is_already_open_only_where_it_was_opened_from(cx: &mut TestAppContext) {
    let (workspace, cx) = workspace(cx, false);
    let session = cx.new(|cx| Session::dormant_remote(login("alice"), cx));
    let tabs = |cx: &mut VisualTestContext| {
        workspace.read_with(cx, |workspace, _| (workspace.tabs.len(), workspace.active))
    };

    reconnect_as(&session, "alice", cx);
    open_hosts(&workspace, &session, cx);
    // Over a new connection to the same account it is the same file, and the
    // pane that has it open is the one to look at.
    reconnect_as(&session, "alice", cx);
    open_hosts(&workspace, &session, cx);
    assert_eq!(tabs(cx), (1, 0));

    // The session now leads somewhere else, and so does the path.
    reconnect_as(&session, "bob", cx);
    open_hosts(&workspace, &session, cx);
    assert_eq!(tabs(cx), (2, 1));

    // Both are open from here on, each found from where it was opened.
    reconnect_as(&session, "alice", cx);
    open_hosts(&workspace, &session, cx);
    assert_eq!(tabs(cx), (2, 0));
}

#[gpui::test]
fn a_password_is_not_sent_to_a_host_the_file_is_not_on(cx: &mut TestAppContext) {
    let (workspace, cx) = workspace(cx, false);
    let session = cx.new(|cx| Session::dormant_remote(login("alice"), cx));
    reconnect_as(&session, "alice", cx);
    open_hosts(&workspace, &session, cx);
    workspace.update_in(cx, |workspace, window, cx| {
        let pane = workspace.tabs[0].editors().remove(0);
        workspace.ask_sudo_password(pane, RootPurpose::Unlock, window, cx);
    });

    reconnect_as(&session, "bob", cx);
    workspace.update_in(cx, |workspace, window, cx| {
        workspace.submit_sudo_password("hunter2".to_owned(), window, cx);
        // Refused on the spot, where a password that had been sent would still
        // be waiting for its answer.
        let prompt = workspace.sudo_prompt.as_ref().expect("the question stands");
        assert!(!prompt.busy);
        let error = prompt.error.as_ref().expect("the refusal is explained");
        assert!(error.contains("alice@127.0.0.1:1"), "{error}");
        assert!(error.contains("bob@127.0.0.1:1"), "{error}");
    });
}
