//! Thin Jira Cloud REST client. Errors are plain strings for the UI;
//! auth failures start with "AUTH:" so the UI can prompt the user to re-authenticate.

use crate::aggregate::{Issue, Person, Sprint, Worklog};
use chrono::{DateTime, Utc};
use futures::{StreamExt, stream};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;
use std::time::Duration;
use url::Url;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Credentials {
    pub base_url: String,
    pub email: String,
    pub token: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("base_url", &self.base_url)
            .field("email", &self.email)
            .field("token", &"[REDACTED]")
            .finish()
    }
}

#[derive(Clone, Debug)]
pub struct UserIdentity {
    pub display_name: String,
    pub avatar_url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    pub id: u64,
    pub name: String,
    pub project: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SprintInfo {
    pub id: u64,
    pub name: String,
    pub state: String,
    pub start: Option<DateTime<Utc>>,
    pub end: Option<DateTime<Utc>>,
}

#[derive(Clone)]
pub struct Jira {
    http: reqwest::Client,
    creds: Credentials,
}

type Res<T> = Result<T, String>;

/// Validates and normalizes a Jira Cloud site URL.
/// Enforces HTTPS and rejects embedded credentials or malformed hosts.
pub fn normalize_base_url(raw: &str) -> Res<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("L'adresse Jira est requise".into());
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let mut parsed = Url::parse(&candidate).map_err(|_| "Adresse Jira invalide".to_string())?;
    if parsed.scheme() != "https" {
        return Err("Seules les adresses HTTPS sont autorisées".into());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("L'adresse Jira ne doit pas contenir d'identifiants".into());
    }
    if parsed.host_str().is_none_or(|h| h.is_empty()) {
        return Err("Adresse Jira invalide".into());
    }
    parsed.set_query(None);
    parsed.set_fragment(None);
    Ok(parsed.as_str().trim_end_matches('/').to_string())
}

fn date(v: &Value) -> Option<DateTime<Utc>> {
    let s = v.as_str()?;
    DateTime::parse_from_rfc3339(s)
        .or_else(|_| DateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f%z"))
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

fn person(v: &Value) -> Option<Person> {
    Some(Person {
        account_id: v["accountId"].as_str()?.into(),
        name: v["displayName"].as_str().unwrap_or("?").into(),
        avatar: v["avatarUrls"]["48x48"].as_str().map(Into::into),
    })
}

fn worklog(v: &Value) -> Option<Worklog> {
    Some(Worklog { author: person(&v["author"])?, started: date(&v["started"])?, seconds: v["timeSpentSeconds"].as_i64()? })
}

fn sprint_info(v: &Value) -> SprintInfo {
    let state = v["state"].as_str().unwrap_or_default().to_string();
    // An active sprint keeps counting until it is closed, whatever its planned end.
    let end = if state == "closed" { date(&v["completeDate"]).or_else(|| date(&v["endDate"])) } else { None };
    SprintInfo { id: v["id"].as_u64().unwrap_or_default(), name: v["name"].as_str().unwrap_or("?").into(), state, start: date(&v["startDate"]), end }
}

impl Jira {
    pub fn new(mut creds: Credentials) -> Res<Self> {
        creds.base_url = normalize_base_url(&creds.base_url)?;
        creds.email = creds.email.trim().to_string();
        creds.token = creds.token.trim().to_string();
        let http = reqwest::Client::builder()
            .https_only(true)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| format!("Client HTTP indisponible : {e}"))?;
        Ok(Jira { http, creds })
    }

    pub fn credentials(&self) -> &Credentials {
        &self.creds
    }

    async fn get(&self, path: &str, query: &[(&str, String)]) -> Res<Value> {
        let res = self
            .http
            .get(format!("{}{}", self.creds.base_url, path))
            .basic_auth(&self.creds.email, Some(&self.creds.token))
            .query(query)
            .send()
            .await
            .map_err(|e| format!("Impossible de joindre Jira : {e}"))?;
        let status = res.status();
        if status == 401 || status == 403 {
            return Err("AUTH: identifiants refusés par Jira".into());
        }
        if !status.is_success() {
            let body = res.text().await.unwrap_or_default();
            return Err(format!("Jira a répondu {status} : {}", body.chars().take(300).collect::<String>()));
        }
        res.json().await.map_err(|e| format!("Réponse Jira illisible : {e}"))
    }

    /// Follows startAt pagination; `key` is the array field ("values", "issues", "worklogs").
    async fn paged(&self, path: &str, query: &[(&str, String)], key: &str) -> Res<Vec<Value>> {
        let mut all = vec![];
        loop {
            let mut q = query.to_vec();
            q.push(("startAt", all.len().to_string()));
            let page = self.get(path, &q).await?;
            let items = page[key].as_array().cloned().unwrap_or_default();
            let n = items.len();
            all.extend(items);
            let total = page["total"].as_u64().map(|t| t as usize);
            if n == 0 || page["isLast"].as_bool() == Some(true) || total.is_some_and(|t| all.len() >= t) {
                return Ok(all);
            }
        }
    }

    pub async fn myself(&self) -> Res<UserIdentity> {
        let me = self.get("/rest/api/3/myself", &[]).await?;
        let avatar_url = me["avatarUrls"]["48x48"]
            .as_str()
            .or_else(|| me["avatarUrls"]["32x32"].as_str())
            .map(Into::into);
        Ok(UserIdentity {
            display_name: me["displayName"].as_str().unwrap_or("?").into(),
            avatar_url,
        })
    }

    pub async fn story_points_field(&self) -> Res<Option<String>> {
        let fields = self.get("/rest/api/3/field", &[]).await?;
        let fields = fields.as_array().cloned().unwrap_or_default();
        let name = |f: &Value| f["name"].as_str().unwrap_or_default().to_lowercase();
        let pick = |want: &str| fields.iter().find(|f| name(f) == want);
        let found = pick("story point estimate")
            .or_else(|| pick("story points"))
            .or_else(|| fields.iter().find(|f| name(f).contains("story point")));
        Ok(found.and_then(|f| f["id"].as_str()).map(Into::into))
    }

    pub async fn boards(&self) -> Res<Vec<Board>> {
        // Team-managed boards are "simple" and can have sprints too; only kanban never does.
        let values = self.paged("/rest/agile/1.0/board", &[], "values").await?;
        Ok(values
            .iter()
            .filter(|b| b["type"].as_str() != Some("kanban"))
            .map(|b| Board {
                id: b["id"].as_u64().unwrap_or_default(),
                name: b["name"].as_str().unwrap_or("?").into(),
                project: b["location"]["projectKey"].as_str().map(Into::into),
            })
            .collect())
    }

    pub async fn sprints(&self, board_id: u64) -> Res<Vec<SprintInfo>> {
        let values = self.paged(&format!("/rest/agile/1.0/board/{board_id}/sprint"), &[("state", "active,closed".into())], "values").await?;
        let mut sprints: Vec<_> = values.iter().map(sprint_info).collect();
        sprints.sort_by_key(|a| std::cmp::Reverse(a.start));
        Ok(sprints)
    }

    pub async fn sprint(&self, id: u64, sp_field: Option<&str>) -> Res<Sprint> {
        let info = sprint_info(&self.get(&format!("/rest/agile/1.0/sprint/{id}"), &[]).await?);
        let mut fields = "summary,status,assignee,issuetype,parent,worklog".to_string();
        if let Some(f) = sp_field {
            fields = format!("{fields},{f}");
        }
        let raw = self
            .paged(&format!("/rest/agile/1.0/sprint/{id}/issue"), &[("fields", fields), ("maxResults", "100".into())], "issues")
            .await?;

        let futures: Vec<_> = raw.iter().map(|v| self.issue(v, sp_field)).collect();
        let issues: Vec<Res<Issue>> = stream::iter(futures).buffer_unordered(8).collect().await;
        Ok(Sprint { id, name: info.name, start: info.start, end: info.end, issues: issues.into_iter().collect::<Res<_>>()? })
    }

    async fn issue(&self, v: &Value, sp_field: Option<&str>) -> Res<Issue> {
        let key = v["key"].as_str().unwrap_or_default().to_string();
        let f = &v["fields"];
        let embedded = &f["worklog"];
        // The issue payload embeds at most 20 worklogs; fetch the rest when truncated.
        let logs = if embedded["total"].as_u64().unwrap_or(0) > embedded["worklogs"].as_array().map_or(0, |a| a.len() as u64) {
            self.paged(&format!("/rest/api/3/issue/{key}/worklog"), &[], "worklogs").await?
        } else {
            embedded["worklogs"].as_array().cloned().unwrap_or_default()
        };
        Ok(Issue {
            summary: f["summary"].as_str().unwrap_or_default().into(),
            status: f["status"]["name"].as_str().unwrap_or_default().into(),
            done: f["status"]["statusCategory"]["key"].as_str() == Some("done"),
            parent_key: if f["issuetype"]["subtask"].as_bool() == Some(true) { f["parent"]["key"].as_str().map(Into::into) } else { None },
            assignee: person(&f["assignee"]),
            points: sp_field.and_then(|sp| f[sp].as_f64()),
            worklogs: logs.iter().filter_map(worklog).collect(),
            key,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_url_enforces_https_and_strips_junk() {
        assert_eq!(normalize_base_url("mon-equipe.atlassian.net").unwrap(), "https://mon-equipe.atlassian.net");
        assert_eq!(normalize_base_url("  https://mon-equipe.atlassian.net/?foo=1#bar  ").unwrap(), "https://mon-equipe.atlassian.net");
        assert!(normalize_base_url("http://mon-equipe.atlassian.net").is_err());
        assert!(normalize_base_url("javascript:alert(1)").is_err());
        assert!(normalize_base_url("https://user:pass@mon-equipe.atlassian.net").is_err());
        assert!(normalize_base_url("   ").is_err());
    }

    #[test]
    fn credentials_debug_redacts_token() {
        let c = Credentials {
            base_url: "https://a.atlassian.net".into(),
            email: "a@b.c".into(),
            token: "super-secret-value".into(),
        };
        let dbg = format!("{c:?}");
        assert!(dbg.contains("[REDACTED]"));
        assert!(!dbg.contains("super-secret-value"));
    }
}
