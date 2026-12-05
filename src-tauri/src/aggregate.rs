//! Pure aggregation: sprints + issues + worklogs → dashboard numbers.

use chrono::{DateTime, Utc};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub account_id: String,
    pub name: String,
    pub avatar: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Worklog {
    pub author: Person,
    pub started: DateTime<Utc>,
    pub seconds: i64,
}

#[derive(Clone, Debug)]
pub struct Issue {
    pub key: String,
    pub summary: String,
    pub status: String,
    pub done: bool,
    /// Only set for sub-tasks (an epic parent is not a roll-up target).
    pub parent_key: Option<String>,
    pub assignee: Option<Person>,
    pub points: Option<f64>,
    pub worklogs: Vec<Worklog>,
}

#[derive(Clone, Debug)]
pub struct Sprint {
    pub id: u64,
    pub name: String,
    pub start: Option<DateTime<Utc>>,
    /// None while the sprint is active: everything after start counts.
    pub end: Option<DateTime<Utc>>,
    pub issues: Vec<Issue>,
}

#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Kpi {
    pub hours: f64,
    pub points: f64,
    pub points_done: f64,
    pub hours_per_point: Option<f64>,
    pub issue_count: usize,
    /// Share of pointed issues with no time logged (0..1).
    pub points_without_time: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonStats {
    pub person: Person,
    pub hours: f64,
    pub points: f64,
    pub hours_per_point: Option<f64>,
    pub issue_count: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SprintStats {
    pub id: u64,
    pub name: String,
    pub hours: f64,
    pub points: f64,
    pub points_done: f64,
    pub hours_per_point: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Contributor {
    pub person: Person,
    pub hours: f64,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Flag {
    Overrun,
    PointsNoTime,
    TimeNoPoints,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueRow {
    pub key: String,
    pub summary: String,
    pub status: String,
    pub done: bool,
    pub sprint: String,
    pub assignee: Option<Person>,
    pub points: Option<f64>,
    pub hours: f64,
    pub hours_per_point: Option<f64>,
    pub contributors: Vec<Contributor>,
    pub flags: Vec<Flag>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub kpi: Kpi,
    pub people: Vec<PersonStats>,
    pub sprints: Vec<SprintStats>,
    pub issues: Vec<IssueRow>,
}

/// One deduplicated issue, with sub-task worklogs rolled in and every
/// worklog attributed to a sprint index.
struct Row<'a> {
    issue: &'a Issue,
    points: Option<f64>,
    sprints: Vec<usize>,
    logs: Vec<(&'a Worklog, usize)>,
}

fn hours(seconds: i64) -> f64 {
    seconds as f64 / 3600.0
}

fn ratio(h: f64, p: f64) -> Option<f64> {
    (p > 0.0).then(|| h / p)
}

fn rows(sprints: &[Sprint], dates_only: bool) -> Vec<Row<'_>> {
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut rows: Vec<Row> = vec![];
    for (si, s) in sprints.iter().enumerate() {
        for issue in &s.issues {
            match index.get(issue.key.as_str()) {
                Some(&i) => rows[i].sprints.push(si),
                None => {
                    index.insert(&issue.key, rows.len());
                    rows.push(Row { issue, points: issue.points, sprints: vec![si], logs: vec![] });
                }
            }
        }
    }

    let in_sprint = |s: &Sprint, t: DateTime<Utc>| s.start.is_some_and(|a| a <= t) && s.end.is_none_or(|b| t <= b);
    let parent_of = |r: &Row| r.issue.parent_key.as_deref().and_then(|p| index.get(p).copied());

    for i in 0..rows.len() {
        let target = parent_of(&rows[i]).unwrap_or(i);
        let issue = rows[i].issue;
        // Sub-task points only count when the parent story has none of its own.
        if target != i
            && rows[target].issue.points.is_none()
            && let Some(p) = issue.points
        {
            *rows[target].points.get_or_insert(0.0) += p;
        }
        let candidates = rows[target].sprints.clone();
        for w in &issue.worklogs {
            let hit = candidates.iter().copied().find(|&si| in_sprint(&sprints[si], w.started));
            let fallback = if dates_only { None } else { candidates.last().copied() };
            if let Some(si) = hit.or(fallback) {
                rows[target].logs.push((w, si));
            }
        }
    }

    rows.into_iter().filter(|r| parent_of(r).is_none()).collect()
}

/// `person`: account id to focus on — hours become that person's worklogs and
/// points those of issues assigned to them. `people` is never filtered.
pub fn build(sprints: &[Sprint], dates_only: bool, person: Option<&str>) -> Dashboard {
    let rows = rows(sprints, dates_only);
    let is_focus = |p: &Person| person.is_none_or(|id| p.account_id == id);

    let mut sprint_stats: Vec<SprintStats> = sprints
        .iter()
        .map(|s| SprintStats { id: s.id, name: s.name.clone(), hours: 0.0, points: 0.0, points_done: 0.0, hours_per_point: None })
        .collect();
    let mut kpi = Kpi::default();
    let mut issues = vec![];

    for r in &rows {
        let owns = person.is_none() || r.issue.assignee.as_ref().is_some_and(is_focus);
        let logs: Vec<_> = r.logs.iter().filter(|(w, _)| is_focus(&w.author)).collect();
        if !owns && logs.is_empty() {
            continue;
        }
        let home = *r.sprints.last().unwrap();

        let mut contributors: Vec<Contributor> = vec![];
        for (w, si) in &logs {
            let h = hours(w.seconds);
            sprint_stats[*si].hours += h;
            match contributors.iter_mut().find(|c| c.person.account_id == w.author.account_id) {
                Some(c) => c.hours += h,
                None => contributors.push(Contributor { person: w.author.clone(), hours: h }),
            }
        }
        contributors.sort_by(|a, b| b.hours.total_cmp(&a.hours));
        let h: f64 = contributors.iter().map(|c| c.hours).sum();

        if owns && let Some(p) = r.points {
            sprint_stats[home].points += p;
            kpi.points += p;
            if r.issue.done {
                sprint_stats[home].points_done += p;
                kpi.points_done += p;
            }
        }
        kpi.hours += h;

        issues.push(IssueRow {
            key: r.issue.key.clone(),
            summary: r.issue.summary.clone(),
            status: r.issue.status.clone(),
            done: r.issue.done,
            sprint: sprints[home].name.clone(),
            assignee: r.issue.assignee.clone(),
            points: r.points,
            hours: h,
            hours_per_point: r.points.and_then(|p| ratio(h, p)),
            contributors,
            flags: vec![],
        });
    }

    let mut ratios: Vec<f64> = issues.iter().filter(|i| i.hours > 0.0).filter_map(|i| i.hours_per_point).collect();
    ratios.sort_by(f64::total_cmp);
    let median = ratios.get(ratios.len() / 2).copied();
    for i in &mut issues {
        let pointed = i.points.is_some_and(|p| p > 0.0);
        if let (Some(r), Some(m)) = (i.hours_per_point, median)
            && ratios.len() >= 3
            && r > 2.0 * m
        {
            i.flags.push(Flag::Overrun);
        }
        if pointed && i.hours == 0.0 {
            i.flags.push(Flag::PointsNoTime);
        }
        if !pointed && i.hours > 0.0 {
            i.flags.push(Flag::TimeNoPoints);
        }
    }

    let pointed = issues.iter().filter(|i| i.points.is_some_and(|p| p > 0.0)).count();
    let pointed_no_time = issues.iter().filter(|i| i.flags.contains(&Flag::PointsNoTime)).count();
    kpi.issue_count = issues.len();
    kpi.hours_per_point = ratio(kpi.hours, kpi.points);
    kpi.points_without_time = (pointed > 0).then(|| pointed_no_time as f64 / pointed as f64);
    for s in &mut sprint_stats {
        s.hours_per_point = ratio(s.hours, s.points);
    }

    Dashboard { kpi, people: people(&rows), sprints: sprint_stats, issues }
}

fn people(rows: &[Row]) -> Vec<PersonStats> {
    let mut stats: Vec<PersonStats> = vec![];
    let mut by_id: HashMap<String, usize> = HashMap::new();
    let mut touched: HashMap<String, HashSet<String>> = HashMap::new();
    let mut entry = |p: &Person, key: &str, h: f64, pts: f64, stats: &mut Vec<PersonStats>| {
        let idx = match by_id.get(&p.account_id) {
            Some(&i) => i,
            None => {
                let i = stats.len();
                by_id.insert(p.account_id.clone(), i);
                stats.push(PersonStats { person: p.clone(), hours: 0.0, points: 0.0, hours_per_point: None, issue_count: 0 });
                i
            }
        };
        let s = &mut stats[idx];
        s.hours += h;
        s.points += pts;
        let t = touched.entry(p.account_id.clone()).or_default();
        t.insert(key.to_string());
        s.issue_count = t.len();
    };
    for r in rows {
        let key = r.issue.key.as_str();
        if let Some(a) = &r.issue.assignee {
            entry(a, key, 0.0, r.points.unwrap_or(0.0), &mut stats);
        }
        for (w, _) in &r.logs {
            entry(&w.author, key, hours(w.seconds), 0.0, &mut stats);
        }
    }
    for s in &mut stats {
        s.hours_per_point = ratio(s.hours, s.points);
    }
    stats.sort_by(|a, b| b.hours.total_cmp(&a.hours));
    stats
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(id: &str) -> Person {
        Person { account_id: id.into(), name: id.to_uppercase(), avatar: None }
    }
    fn t(day: u32) -> DateTime<Utc> {
        format!("2026-10-{day:02}T10:00:00Z").parse().unwrap()
    }
    fn wl(who: &str, day: u32, h: i64) -> Worklog {
        Worklog { author: p(who), started: t(day), seconds: h * 3600 }
    }
    fn issue(key: &str, assignee: &str, points: Option<f64>, worklogs: Vec<Worklog>) -> Issue {
        Issue {
            key: key.into(),
            summary: key.into(),
            status: "Done".into(),
            done: true,
            parent_key: None,
            assignee: Some(p(assignee)),
            points,
            worklogs,
        }
    }
    fn sprint(id: u64, start: u32, end: u32, issues: Vec<Issue>) -> Sprint {
        Sprint { id, name: format!("S{id}"), start: Some(t(start)), end: Some(t(end)), issues }
    }
    fn person<'a>(d: &'a Dashboard, id: &str) -> &'a PersonStats {
        d.people.iter().find(|s| s.person.account_id == id).unwrap()
    }

    #[test]
    fn worklog_counts_for_author_not_assignee() {
        let s = sprint(1, 1, 14, vec![issue("A-1", "alice", Some(2.0), vec![wl("bob", 3, 4)])]);
        let d = build(&[s], false, None);
        assert_eq!(person(&d, "bob").hours, 4.0);
        assert_eq!(person(&d, "alice").hours, 0.0);
        assert_eq!(person(&d, "alice").points, 2.0);
        assert_eq!(d.kpi.hours_per_point, Some(2.0));
    }

    #[test]
    fn subtask_rolls_up_into_parent() {
        let mut sub = issue("A-2", "bob", None, vec![wl("bob", 3, 3)]);
        sub.parent_key = Some("A-1".into());
        let s = sprint(1, 1, 14, vec![issue("A-1", "alice", Some(3.0), vec![wl("alice", 2, 1)]), sub]);
        let d = build(&[s], false, None);
        assert_eq!(d.issues.len(), 1);
        assert_eq!(d.issues[0].hours, 4.0);
        assert_eq!(d.issues[0].contributors.len(), 2);
    }

    #[test]
    fn carried_over_issue_counted_once_and_split_by_date() {
        let a = issue("A-1", "alice", Some(5.0), vec![wl("alice", 3, 2), wl("alice", 17, 6)]);
        let s1 = sprint(1, 1, 14, vec![a.clone()]);
        let s2 = sprint(2, 15, 28, vec![a]);
        let d = build(&[s1, s2], false, None);
        assert_eq!(d.issues.len(), 1);
        assert_eq!(d.kpi.points, 5.0);
        assert_eq!(d.sprints[0].hours, 2.0);
        assert_eq!(d.sprints[1].hours, 6.0);
        assert_eq!(d.sprints[0].points, 0.0);
        assert_eq!(d.sprints[1].points, 5.0);
    }

    #[test]
    fn dates_only_drops_worklogs_outside_sprints() {
        let s = sprint(1, 1, 14, vec![issue("A-1", "alice", Some(1.0), vec![wl("alice", 3, 1), wl("alice", 20, 5)])]);
        assert_eq!(build(std::slice::from_ref(&s), false, None).kpi.hours, 6.0);
        assert_eq!(build(&[s], true, None).kpi.hours, 1.0);
    }

    #[test]
    fn person_focus_and_flags() {
        let s = sprint(
            1,
            1,
            14,
            vec![
                issue("A-1", "alice", Some(1.0), vec![wl("alice", 2, 1)]),
                issue("A-2", "alice", Some(1.0), vec![wl("alice", 2, 1)]),
                issue("A-3", "alice", Some(1.0), vec![wl("alice", 2, 9)]),
                issue("A-4", "bob", Some(2.0), vec![]),
                issue("A-5", "bob", None, vec![wl("bob", 2, 1)]),
            ],
        );
        let d = build(std::slice::from_ref(&s), false, None);
        let flags = |k: &str| &d.issues.iter().find(|i| i.key == k).unwrap().flags;
        assert_eq!(flags("A-3"), &vec![Flag::Overrun]);
        assert_eq!(flags("A-4"), &vec![Flag::PointsNoTime]);
        assert_eq!(flags("A-5"), &vec![Flag::TimeNoPoints]);
        assert_eq!(d.kpi.points_without_time, Some(0.25));

        let bob = build(&[s], false, Some("bob"));
        assert_eq!(bob.kpi.hours, 1.0);
        assert_eq!(bob.kpi.points, 2.0);
        assert_eq!(bob.issues.len(), 2);
        assert_eq!(bob.people.len(), 2);
    }

    #[test]
    fn empty_sprints_produce_empty_dashboard() {
        let d = build(&[], false, None);
        assert_eq!(d.kpi.hours, 0.0);
        assert_eq!(d.kpi.points, 0.0);
        assert_eq!(d.kpi.hours_per_point, None);
        assert!(d.people.is_empty());
        assert!(d.issues.is_empty());
    }
}
