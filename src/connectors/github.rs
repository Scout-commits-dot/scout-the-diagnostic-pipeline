
use anyhow::{bail, Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;

const GITHUB_API: &str = "https://api.github.com";
const GITHUB_API_VERSION: &str = "2026-03-10";

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubUser {
    pub login: String,

    #[serde(default)]
    pub id: Option<u64>,

    #[serde(default)]
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubIssueComment {
    pub id: u64,

    #[serde(default)]
    pub body: Option<String>,

    pub html_url: String,

    pub user: GitHubUser,

    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubReaction {
    pub id: u64,

    pub user: GitHubUser,

    pub content: String,

    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubCreatedComment {
    pub id: u64,
    pub html_url: String,
    pub body: String,
    pub user: GitHubUser,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubIssue {
    pub id: u64,
    pub number: u64,
    pub title: String,

    #[serde(default)]
    pub body: Option<String>,

    pub html_url: String,

    #[serde(default)]
    pub state: Option<String>,

    pub user: GitHubUser,

    #[serde(default)]
    pub repository_url: Option<String>,

    #[serde(default)]
    pub comments: Option<u64>,

    #[serde(default)]
    pub pull_request: Option<serde_json::Value>,
}

pub struct GitHubConnector {
    access_token: Option<String>,
    client: Client,
}

impl GitHubConnector {
    pub fn new(access_token: Option<String>) -> Result<Self> {
        let client = Client::builder()
            .user_agent("SCOUT-CLI")
            .build()
            .context("Failed to create GitHub HTTP client")?;

        Ok(Self {
            access_token,
            client,
        })
    }

    pub fn name(&self) -> &'static str {
        "GitHub"
    }

    pub fn is_authenticated(&self) -> bool {
        self.access_token
            .as_deref()
            .map(|token| !token.trim().is_empty())
            .unwrap_or(false)
    }

    pub fn get_issue(
        &self,
        owner: &str,
        repo: &str,
        issue_number: u64,
    ) -> Result<GitHubIssue> {
        if owner.trim().is_empty() {
            bail!("GitHub repository owner is empty.");
        }

        if repo.trim().is_empty() {
            bail!("GitHub repository name is empty.");
        }

        if issue_number == 0 {
            bail!("GitHub issue number must be greater than zero.");
        }

        let url = format!(
            "{}/repos/{}/{}/issues/{}",
            GITHUB_API,
            owner,
            repo,
            issue_number
        );

        let mut request = self
            .client
            .get(&url)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", GITHUB_API_VERSION);

        if let Some(token) = &self.access_token {
            if !token.trim().is_empty() {
                request = request.bearer_auth(token);
            }
        }

        let response = request
            .send()
            .context("Failed to contact GitHub REST API")?;

        let status = response.status();

        if !status.is_success() {
            let body = response
                .text()
                .unwrap_or_else(|_| {
                    "Unable to read GitHub API response.".to_string()
                });

            bail!(
                "GitHub API rejected the request (HTTP {}): {}",
                status,
                sanitize_error(&body)
            );
        }

        response
            .json::<GitHubIssue>()
            .context("GitHub returned an unexpected issue response")
    
   }

    pub fn list_open_issues(
        &self,
        owner: &str,
        repo: &str,
    ) -> Result<Vec<GitHubIssue>> {
        if owner.trim().is_empty() {
            bail!("GitHub repository owner is empty.");
        }

        if repo.trim().is_empty() {
            bail!("GitHub repository name is empty.");
        }

        let url = format!(
            "{}/repos/{}/{}/issues",
            GITHUB_API,
            owner,
            repo
        );

        let mut request = self
            .client
            .get(&url)
            .query(&[
                ("state", "open"),
                ("per_page", "10"),
                ("sort", "updated"),
                ("direction", "desc"),
            ])
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", GITHUB_API_VERSION);

        if let Some(token) = &self.access_token {
            if !token.trim().is_empty() {
                request = request.bearer_auth(token);
            }
        }

        let response = request
            .send()
            .context("Failed to contact GitHub REST API")?;

        let status = response.status();

        if !status.is_success() {
            let body = response
                .text()
                .unwrap_or_else(|_| {
                    "Unable to read GitHub API response.".to_string()
                });

            bail!(
                "GitHub API rejected the request (HTTP {}): {}",
                status,
                sanitize_error(&body)
            );
        }

        response
            .json::<Vec<GitHubIssue>>()
            .context("GitHub returned an unexpected issue list response")
    }
 

    pub fn issue_to_event(&self, issue: &GitHubIssue) -> crate::core::ScoutEvent {
        let event_type = if issue.pull_request.is_some() {
            crate::core::EventType::ApiChange
        } else {
            crate::core::EventType::RepositoryIssue
        };

        crate::core::ScoutEvent::new(
            crate::core::ScoutEvent::generate_id(),
            event_type,
            crate::core::EventSource::Repository,
            issue.title.clone(),
        )
        .with_platform("GitHub")
        .with_channel("Issue")
        .with_resource(format!("{}/{}", issue.user.login, issue.number))
        .with_resource_type(if issue.pull_request.is_some() {
            "Pull Request"
        } else {
            "Issue"
        })
        .with_signal(
            issue
                .body
                .clone()
                .unwrap_or_else(|| "[No issue body provided]".to_string()),
        )
        .with_author_username(issue.user.login.clone())
        .with_author_url(
            issue
                .user
                .html_url
                .clone()
                .unwrap_or_else(|| "unknown".to_string()),
        )
        .with_source_url(issue.html_url.clone())
        .with_confidence(0.95)
    }

    pub fn list_issue_comments(
    &self,
    owner: &str,
    repo: &str,
    issue_number: u64,
) -> Result<Vec<GitHubIssueComment>> {
    if owner.trim().is_empty() {
        bail!("GitHub repository owner is empty.");
    }

    if repo.trim().is_empty() {
        bail!("GitHub repository name is empty.");
    }

    if issue_number == 0 {
        bail!("GitHub issue number must be greater than zero.");
    }

    let url = format!(
        "{}/repos/{}/{}/issues/{}/comments",
        GITHUB_API,
        owner,
        repo,
        issue_number
    );

    let mut request = self
        .client
        .get(&url)
        .query(&[
            ("per_page", "100"),
            ("sort", "created"),
            ("direction", "asc"),
        ])
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", GITHUB_API_VERSION);

    if let Some(token) = &self.access_token {
        if !token.trim().is_empty() {
            request = request.bearer_auth(token);
        }
    }

    let response = request
        .send()
        .context("Failed to contact GitHub issue comments API")?;

    let status = response.status();

    if !status.is_success() {
        let body = response
            .text()
            .unwrap_or_else(|_| {
                "Unable to read GitHub API response.".to_string()
            });

        bail!(
            "GitHub API rejected the request (HTTP {}): {}",
            status,
            sanitize_error(&body)
        );
    }

    response
        .json::<Vec<GitHubIssueComment>>()
        .context("GitHub returned an unexpected issue comments response")
}

 pub fn list_comment_reactions(
    &self,
    owner: &str,
    repo: &str,
    comment_id: u64,
) -> Result<Vec<GitHubReaction>> {
    if owner.trim().is_empty() {
        bail!("GitHub repository owner is empty.");
    }

    if repo.trim().is_empty() {
        bail!("GitHub repository name is empty.");
    }

    if comment_id == 0 {
        bail!("GitHub comment ID must be greater than zero.");
    }

    let url = format!(
        "{}/repos/{}/{}/issues/comments/{}/reactions",
        GITHUB_API,
        owner,
        repo,
        comment_id
    );

    let mut request = self
        .client
        .get(&url)
        .query(&[("per_page", "100")])
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", GITHUB_API_VERSION);

    if let Some(token) = &self.access_token {
        if !token.trim().is_empty() {
            request = request.bearer_auth(token);
        }
    }

    let response = request
        .send()
        .context("Failed to contact GitHub comment reactions API")?;

    let status = response.status();

    if !status.is_success() {
        let body = response
            .text()
            .unwrap_or_else(|_| {
                "Unable to read GitHub API response.".to_string()
            });

        bail!(
            "GitHub API rejected the request (HTTP {}): {}",
            status,
            sanitize_error(&body)
        );
    }

    response
        .json::<Vec<GitHubReaction>>()
        .context("GitHub returned an unexpected reactions response")
}

 pub fn classify_actor_role(
    &self,
    actor_username: &str,
    original_reporter_username: &str,
) -> crate::core::RecognitionActorRole {
    if actor_username.trim().is_empty() {
        return crate::core::RecognitionActorRole::Unknown;
    }

    if original_reporter_username.trim().is_empty() {
        return crate::core::RecognitionActorRole::Unknown;
    }

    if actor_username.eq_ignore_ascii_case(original_reporter_username) {
        crate::core::RecognitionActorRole::OriginalReporter
    } else {
        crate::core::RecognitionActorRole::OtherParticipant
    }
}

 pub fn comment_mentions_scout(
    &self,
    comment_body: &str,
    scout_username: &str,
) -> bool {
    let body = comment_body.to_lowercase();
    let username = scout_username.trim().to_lowercase();

    if username.is_empty() {
        return false;
    }

    body.contains(&format!("@{}", username))
}

pub fn observe_scout_comment(
    &self,
    owner: &str,
    repo: &str,
    issue_number: u64,
    scout_comment_id: u64,
    recognition_id: &str,
    event_id: &str,
    original_reporter_username: &str,
    scout_username: &str,
) -> Result<Vec<crate::core::RecognitionEngagement>> {
    let comments =
        self.list_issue_comments(owner, repo, issue_number)?;

    let mut engagements = Vec::new();

    // ---------------------------------------------------------
    // 1. Observe reactions directly attached to SCOUT's comment
    // ---------------------------------------------------------

    let reactions =
        self.list_comment_reactions(owner, repo, scout_comment_id)?;

    for reaction in reactions {
        let role = self.classify_actor_role(
            &reaction.user.login,
            original_reporter_username,
        );

        let engagement =
            crate::core::RecognitionEngagement::new(
                recognition_id.to_string(),
                event_id.to_string(),
                crate::core::RecognitionEngagementType::Reaction,
            )
            .with_actor(
                reaction.user.login.clone(),
                reaction.user.html_url.clone(),
                role,
            )
            .with_external_id(reaction.id.to_string());

        engagements.push(engagement);
    }

    // ---------------------------------------------------------
    // 2. Observe explicit mentions of SCOUT in issue comments
    // ---------------------------------------------------------

    for comment in comments {
        let body = comment
            .body
            .clone()
            .unwrap_or_default();

        if !self.comment_mentions_scout(
            &body,
            scout_username,
        ) {
            continue;
        }

        let role = self.classify_actor_role(
            &comment.user.login,
            original_reporter_username,
        );

        let engagement =
            crate::core::RecognitionEngagement::new(
                recognition_id.to_string(),
                event_id.to_string(),
                crate::core::RecognitionEngagementType::Mention,
            )
            .with_actor(
                comment.user.login.clone(),
                comment.user.html_url.clone(),
                role,
            )
            .with_external_id(comment.id.to_string())
            .with_evidence_url(comment.html_url.clone());

        engagements.push(engagement);
    }

    Ok(engagements)
}

pub fn create_issue_comment(
    &self,
    owner: &str,
    repo: &str,
    issue_number: u64,
    body: &str,
) -> Result<GitHubCreatedComment> {
    if !self.is_authenticated() {
        bail!(
            "Creating a GitHub comment requires an authenticated token."
        );
    }

    if owner.trim().is_empty() {
        bail!("GitHub repository owner is empty.");
    }

    if repo.trim().is_empty() {
        bail!("GitHub repository name is empty.");
    }

    if issue_number == 0 {
        bail!("GitHub issue number must be greater than zero.");
    }

    if body.trim().is_empty() {
        bail!("GitHub comment body is empty.");
    }

    let url = format!(
        "{}/repos/{}/{}/issues/{}/comments",
        GITHUB_API,
        owner,
        repo,
        issue_number
    );

    let mut request = self
        .client
        .post(&url)
        .json(&serde_json::json!({
            "body": body
        }))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", GITHUB_API_VERSION);

    if let Some(token) = &self.access_token {
        if !token.trim().is_empty() {
            request = request.bearer_auth(token);
        }
    }

    let response = request
        .send()
        .context("Failed to contact GitHub comment API")?;

    let status = response.status();

    if !status.is_success() {
        let response_body = response
            .text()
            .unwrap_or_else(|_| {
                "Unable to read GitHub API response.".to_string()
            });

        bail!(
            "GitHub API rejected the comment (HTTP {}): {}",
            status,
            sanitize_error(&response_body)
        );
    }

    response
        .json::<GitHubCreatedComment>()
        .context("GitHub returned an unexpected comment response")
}

}



fn sanitize_error(body: &str) -> String {
    body.replace('\n', " ")
        .replace('\r', " ")
        .chars()
        .take(500)
        .collect()
}
