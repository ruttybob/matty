//! Browse channels, find people and create a channel (PLAN §3 M1).

use crate::common::{ME, connected, made, next, on, server, wait_for};
use matty_sync::{ChangeSet, Command, Request};
use serde_json::json;
use wiremock::matchers::body_json;

#[tokio::test(flavor = "multi_thread")]
async fn browse_people_and_create_answer_with_their_change_sets() {
    let server = server().await;
    on(&server, "GET", "teams/t1/channels?page=0").once(json!([
            {"id": "c1", "team_id": "t1", "type": "O", "name": "c1", "display_name": "C1"},
            {"id": "c2", "team_id": "t1", "type": "O", "name": "design", "display_name": "Design", "purpose": "Pixels"}
        ])).await;
    on(&server, "POST", "channels/stats/member_count")
        .and(body_json(json!(["c1", "c2"])))
        .answer(json!({"c1": 4, "c2": 9}))
        .await;
    // New message lists the whole server: by default anyone may message
    // anyone (`RestrictDirectMessage` = `any`).
    on(&server, "GET", "users?active=true")
        .and(wiremock::matchers::query_param_is_missing("in_team"))
        .answer(json!([
            {"id": "ada", "username": "ada", "first_name": "Ada"}
        ]))
        .await;
    on(&server, "POST", "channels")
        .and(body_json(json!({
            "team_id": "t1", "name": "ship-it", "display_name": "Ship it",
            "purpose": "", "type": "O"
        })))
        .answer(made(json!({
            "id": "c9", "team_id": "t1", "type": "O", "name": "ship-it", "display_name": "Ship it"
        })))
        .await;
    on(&server, "GET", format!("channels/c9/members/{ME}"))
        .answer(json!({
            "channel_id": "c9", "user_id": ME, "notify_props": {"mark_unread": "all"}
        }))
        .await;

    let (sync, changes) = connected(&server).await;

    sync.send(Command::Browse {
        team_id: "t1".into(),
    });
    let (channels, members) = wait_for!(
        changes, ChangeSet::Directory { channels, members, .. } => (channels, members)
    );
    assert_eq!(channels.len(), 2);
    assert_eq!(members["c2"], 9);

    sync.send(Command::FindPeople {
        team_id: "t1".into(),
    });
    let users = wait_for!(changes, ChangeSet::People { users, .. } => users);
    assert_eq!(users[0].first_name, "Ada");

    sync.send(Request::CreateChannel {
        team_id: "t1".into(),
        name: "ship-it".into(),
        display_name: "Ship it".into(),
        purpose: String::new(),
        private: false,
    });
    let channel_id = wait_for!(changes, ChangeSet::ChannelReady { channel_id } => channel_id);
    assert_eq!(channel_id, "c9");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_search_answers_with_its_posts_and_then_authors_not_in_the_cache() {
    let server = server().await;
    on(&server, "POST", "teams/t1/posts/search").and(wiremock::matchers::body_partial_json(json!({"terms": "lunch from:ada", "time_zone_offset": 3600}))).once(json!({
            "order": ["p2", "p1"],
            "posts": {
                "p1": {"id": "p1", "channel_id": "c1", "user_id": "ada", "create_at": 1, "message": "lunch?"},
                "p2": {"id": "p2", "channel_id": "c1", "user_id": "ada", "create_at": 2, "message": "lunch!"}
            },
            "matches": {"p1": ["lunch"], "p2": ["lunch"]}
        })).await;
    on(&server, "POST", "users/ids")
        .answer(json!([
            {"id": "ada", "username": "ada", "first_name": "Ada"}
        ]))
        .await;

    let (sync, changes) = connected(&server).await;
    sync.send(Command::Search {
        id: 1,
        team_id: "t1".into(),
        terms: "lunch from:ada".into(),
        time_zone_offset: 3600,
        page: 0,
        all_teams: false,
        cached_first: true,
    });
    let (terms, posts) = wait_for!(
        changes, ChangeSet::Search { terms, posts, .. } => (terms, posts)
    );
    assert_eq!(terms, "lunch from:ada");
    assert_eq!(
        posts.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        ["p2", "p1"]
    );
    let users = wait_for!(changes, ChangeSet::Users(users) => users);
    assert_eq!(users[0].id, "ada");
}

/// `from:` with a first name asks the server for that person's username,
/// which comes from the people already cached.
#[tokio::test(flavor = "multi_thread")]
async fn a_search_from_a_first_name_asks_for_the_username() {
    let server = server().await;
    on(&server, "GET", "users?active=true")
        .answer(json!([
            {"id": "ada", "username": "ada.lovelace", "first_name": "Ada"}
        ]))
        .await;
    on(&server, "POST", "teams/t1/posts/search").and(wiremock::matchers::body_partial_json(json!({"terms": "lunch from:ada.lovelace"}))).once(json!({
            "order": ["p1"],
            "posts": {
                "p1": {"id": "p1", "channel_id": "c1", "user_id": "ada", "create_at": 1, "message": "lunch?"}
            }
        })).await;

    let (sync, changes) = connected(&server).await;
    sync.send(Command::FindPeople {
        team_id: "t1".into(),
    });
    wait_for!(changes, ChangeSet::People { users, .. } => users);
    sync.send(Command::Search {
        id: 1,
        team_id: "t1".into(),
        terms: "lunch from:Ada".into(),
        time_zone_offset: 0,
        page: 0,
        all_teams: false,
        cached_first: true,
    });
    let posts = wait_for!(changes, ChangeSet::Search { posts, .. } => posts);
    assert_eq!(posts[0].id, "p1");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_all_teams_search_asks_the_whole_server() {
    let server = server().await;
    on(&server, "POST", "posts/search").and(wiremock::matchers::body_partial_json(json!({"terms": "lunch"}))).once(json!({
            "order": ["p1"],
            "posts": {
                "p1": {"id": "p1", "channel_id": "c9", "user_id": "ada", "create_at": 1, "message": "lunch?"}
            }
        })).await;
    on(&server, "POST", "files/search")
        .once(json!({"order": [], "file_infos": {}}))
        .await;

    let (sync, changes) = connected(&server).await;
    sync.send(Command::Search {
        id: 1,
        team_id: "t1".into(),
        terms: "lunch".into(),
        time_zone_offset: 0,
        page: 0,
        all_teams: true,
        cached_first: true,
    });
    let posts = wait_for!(changes, ChangeSet::Search { posts, .. } => posts);
    assert_eq!(posts[0].id, "p1");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_search_that_fails_says_which_it_was() {
    let server = server().await;
    on(&server, "POST", "posts/search")
        .answer(wiremock::ResponseTemplate::new(400))
        .await;

    let (sync, changes) = connected(&server).await;
    sync.send(Command::Search {
        id: 2,
        team_id: "t1".into(),
        terms: "lunch".into(),
        time_zone_offset: 0,
        page: 2,
        all_teams: true,
        cached_first: false,
    });
    let failed = wait_for!(
        changes, ChangeSet::SearchFailed { id, .. } => id
    );
    assert_eq!(failed, 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_channel_lists_its_members_and_admins_and_changes_an_admin() {
    let server = server().await;
    on(&server, "GET", "users?in_channel=c1&sort=admin")
        .answer(json!([
            {"id": "ada", "username": "ada", "first_name": "Ada"},
            {"id": "bob", "username": "bob", "first_name": "Bob"}
        ]))
        .await;
    on(&server, "GET", "channels/c1/members")
        .answer(json!([
            {"channel_id": "c1", "user_id": "ada", "roles": "channel_user channel_admin"},
            {"channel_id": "c1", "user_id": "bob", "roles": "channel_user", "scheme_admin": false},
            {"channel_id": "c1", "user_id": "cy", "roles": "channel_user", "scheme_admin": true}
        ]))
        .await;
    on(&server, "PUT", "channels/c1/members/bob/schemeRoles")
        .and(body_json(
            json!({"scheme_admin": true, "scheme_user": true}),
        ))
        .once(json!({"status": "OK"}))
        .await;

    let (sync, changes) = connected(&server).await;

    sync.send(Request::ChannelMembers {
        channel_id: "c1".into(),
    });
    let (users, admins) = wait_for!(
        changes, ChangeSet::ChannelMembers { users, admins, .. } => (users, admins)
    );
    assert_eq!(users.len(), 2);
    assert_eq!(&*admins, ["ada".to_owned(), "cy".to_owned()]);

    sync.send(Request::SetChannelAdmin {
        channel_id: "c1".into(),
        user_id: "bob".into(),
        admin: true,
    });
    next(&changes, |c| matches!(c, ChangeSet::ChannelMembers { .. })).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn channel_files_search_the_channel_newest_first() {
    let server = server().await;
    on(&server, "POST", "teams/t1/files/search").and(wiremock::matchers::body_partial_json(json!({"terms": "channel:c1"}))).once(json!({
            "order": ["f1", "f2", "f3"],
            "file_infos": {
                "f1": {"id": "f1", "channel_id": "c1", "user_id": "ada", "name": "old.png", "create_at": 1},
                "f2": {"id": "f2", "channel_id": "c1", "user_id": "ada", "name": "new.pdf", "create_at": 3},
                "f3": {"id": "f3", "channel_id": "c1", "user_id": "ada", "name": "gone.txt", "create_at": 2, "delete_at": 5}
            }
        })).await;

    let (sync, changes) = connected(&server).await;

    sync.send(Request::ChannelFiles {
        team_id: "t1".into(),
        channel_id: "c1".into(),
    });
    let (channel_id, files) = wait_for!(
        changes, ChangeSet::ChannelFiles { channel_id, files } => (channel_id, files)
    );
    assert_eq!(channel_id, "c1");
    let names: Vec<_> = files.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(names, ["new.pdf", "old.png"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn add_members_offers_the_team_people_not_in_the_channel() {
    let server = server().await;
    on(&server, "GET", "users?in_team=t1&not_in_channel=c1")
        .once(json!([
            {"id": "bo", "username": "bo", "first_name": "Bo"}
        ]))
        .await;

    let (sync, changes) = connected(&server).await;

    sync.send(Request::NonMembers {
        team_id: "t1".into(),
        channel_id: "c1".into(),
        group_constrained: false,
    });
    let (channel_id, users) = wait_for!(
        changes, ChangeSet::NonMembers { channel_id, users } => (channel_id, users)
    );
    assert_eq!(channel_id, "c1");
    assert_eq!(users[0].first_name, "Bo");
}

#[tokio::test(flavor = "multi_thread")]
async fn browse_lists_archived_channels_without_counting_their_members() {
    let server = server().await;
    on(&server, "GET", "teams/t1/channels")
        .answer(json!([
            {"id": "c1", "team_id": "t1", "type": "O", "name": "c1", "display_name": "C1"}
        ]))
        .await;
    on(&server, "GET", "teams/t1/channels/deleted").answer(json!([
            {"id": "old", "team_id": "t1", "type": "O", "name": "old", "display_name": "Old", "delete_at": 5}
        ])).await;
    // The server refuses a count that names an archived channel the user
    // isn't in, so asking for one emptied Browse.
    on(&server, "POST", "channels/stats/member_count")
        .and(body_json(json!(["c1"])))
        .answer(json!({"c1": 4}))
        .await;

    let (sync, changes) = connected(&server).await;

    sync.send(Command::Browse {
        team_id: "t1".into(),
    });
    let (channels, members) = wait_for!(
        changes, ChangeSet::Directory { channels, members, .. } => (channels, members)
    );
    assert_eq!(channels.len(), 2);
    assert_eq!(members["c1"], 4);
}

/// Counts the warnings matty-sync logs, so a test can tell the one at the
/// ceiling from none at all. Installed once per test binary; each test
/// names its team so the counts do not mix.
mod warnings {
    use std::sync::{Mutex, Once};
    use tracing::field::{Field, Visit};
    use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

    static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static INSTALL: Once = Once::new();

    struct Capture;
    struct Message(Option<String>);

    impl Visit for Message {
        fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
            if field.name() == "message" {
                self.0 = Some(format!("{value:?}"));
            }
        }
    }

    impl<S: tracing::Subscriber> Layer<S> for Capture {
        fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
            if *event.metadata().level() == tracing::Level::WARN {
                let mut message = Message(None);
                event.record(&mut message);
                if let Some(text) = message.0 {
                    SEEN.lock().unwrap().push(text);
                }
            }
        }
    }

    pub fn install() {
        INSTALL.call_once(|| {
            let subscriber = tracing_subscriber::registry().with(Capture);
            let _ = tracing::subscriber::set_global_default(subscriber);
        });
    }

    pub fn warnings_about(marker: &str) -> usize {
        SEEN.lock()
            .unwrap()
            .iter()
            .filter(|text| text.contains(marker))
            .count()
    }
}

/// The first `required` pages answer once each. The pages a first load asks
/// for beside a short one may answer too; what they hold is dropped, as the
/// list stops at the first short page. The page past the ceiling is never
/// asked for.
async fn people_pages(
    server: &wiremock::MockServer,
    body_for: impl Fn(usize) -> Vec<serde_json::Value>,
    required: usize,
) {
    let users = |page: usize, body: Vec<serde_json::Value>| {
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path("/api/v4/users"))
            .and(wiremock::matchers::query_param("active", "true"))
            .and(wiremock::matchers::query_param("page", page.to_string()))
            .respond_with(wiremock::ResponseTemplate::new(200).set_body_json(body))
    };
    for page in 0..required {
        users(page, body_for(page)).expect(1).mount(server).await;
    }
    for page in required..required.clamp(10, 50) {
        users(page, body_for(page)).expect(..).mount(server).await;
    }
    users(50, Vec::new()).expect(0).mount(server).await;
}

async fn people_of(
    server: &wiremock::MockServer,
    team_id: &str,
) -> std::sync::Arc<[matty_api::models::User]> {
    let (sync, changes) = connected(server).await;
    sync.send(Command::FindPeople {
        team_id: team_id.into(),
    });
    let ChangeSet::People { users, .. } =
        next(&changes, |c| matches!(c, ChangeSet::People { .. })).await
    else {
        unreachable!()
    };
    users
}

#[tokio::test(flavor = "multi_thread")]
async fn people_pages_hand_no_one_over_twice() {
    warnings::install();
    let server = server().await;
    // The first user of the first page comes back on the second page
    // too: the server hands a user over twice when someone joins
    // between two pages. The second page is short and ends the load.
    // Page 0: 200 users. Page 1: seven users, the first a repeat. The
    // pages asked for beside it answer the same; what they hold is dropped.
    people_pages(
        &server,
        |page| {
            (0..if page == 0 { 200 } else { 7 })
                .map(|index| {
                    let id = if page == 1 && index == 0 {
                        "u0-0".to_string()
                    } else {
                        format!("u{page}-{index}")
                    };
                    json!({"id": id, "username": format!("u{page}-{index}")})
                })
                .collect()
        },
        4,
    )
    .await;
    let users = people_of(&server, "team-twice").await;
    assert_eq!(users.len(), 200 + 6);
    assert_eq!(users.iter().filter(|user| user.id == "u0-0").count(), 1);
    assert_eq!(warnings::warnings_about("team-twice"), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn people_pages_stop_at_the_first_short_page() {
    warnings::install();
    let server = server().await;
    // Three full pages, then one of seven. The pages asked for beside the
    // short one are answered and dropped.
    people_pages(
        &server,
        |page| {
            (0..if page < 3 { 200 } else { 7 })
            .map(|index| {
                json!({"id": format!("p{page}-{index}"), "username": format!("p{page}-{index}")})
            })
            .collect()
        },
        4,
    )
    .await;
    let users = people_of(&server, "team-short").await;
    assert_eq!(users.len(), 3 * 200 + 7);
    assert_eq!(users[607 - 1].id, "p3-6");
    assert_eq!(warnings::warnings_about("team-short"), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn people_pages_stop_at_the_ceiling_with_one_warning() {
    warnings::install();
    let server = server().await;
    people_pages(&server, |page| {
        (0..200)
            .map(|index| json!({"id": format!("c{page}-{index}"), "username": format!("c{page}-{index}")}))
            .collect()
    }, 50)
    .await;
    let users = people_of(&server, "team-ceiling").await;
    assert_eq!(users.len(), 50 * 200);
    assert_eq!(users[50 * 200 - 1].id, "c49-199");
    assert_eq!(warnings::warnings_about("team-ceiling"), 1);
}
