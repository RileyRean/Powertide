use powertide::update::{explain, interval, newer, parse_show, Found};

#[test]
fn versions_compare_by_number() {
    assert!(newer("0.10.0", "0.9.1") && newer("1.0", "0.9.9"));
    assert!(!newer("0.8.0", "0.8.0") && !newer("0.7.9", "0.8.0") && !newer("", "0.8.0") && !newer("1.0~beta", "0.8.0"));
}

#[test]
fn the_newest_version_and_its_news_are_read() {
    let text = "Package: powertide\nVersion: 0.9.0\nNews: One | Two\n\nPackage: powertide\nVersion: 0.10.0\nNews: Three\n\nPackage: powertide\nVersion: 0.8.0\n";
    assert_eq!(parse_show(text), ("0.10.0".into(), vec!["Three".into()]));
    assert_eq!(parse_show(""), (String::new(), vec![]));
}

#[test]
fn checks_are_due_by_the_clock() {
    let (day, hour) = (86400, 3600);
    let f = |checked, tried| Found { checked, tried, ..Default::default() };
    let now = 100 * day;
    assert!(f(0, 0).due("1 days", now) && !f(0, 0).due("off", now));
    assert!(!f(now - day + 60, 0).due("1 days", now) && f(now - day, 0).due("1 days", now));
    assert!(!f(now - day, 0).due("1 weeks", now) && f(now - 7 * day, 0).due("1 weeks", now));
    assert!(!f(0, now - 60).due("1 days", now) && f(0, now - hour).due("1 days", now)); // failed a minute ago
    assert!(f(now + day, now + day).due("1 days", now)); // the clock was set back
}

#[test]
fn a_refused_update_is_told_apart_from_no_internet() {
    assert!(explain("E: The repository 'x' is not signed.").contains("refused"));
    assert!(explain("E: Failed to fetch x  Hash Sum mismatch").contains("refused"));
    assert!(explain("E: Failed to fetch x  Could not resolve 'raw'").contains("internet"));
}

#[test]
fn the_interval_has_the_units_of_rogcontrol() {
    assert_eq!(["6 hours", "1 days", "2 weeks", "1 months"].map(interval), [21600, 86400, 1209600, 2592000].map(Some));
    assert_eq!(["off", "", "days", "x days", "2 years", "-1 days"].map(interval), [None; 6]);
    assert_eq!(interval("0 days"), Some(86400));
}
