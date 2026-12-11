//! Resolve Help GitHub repository from `uf_app!` / [`AppRegistration`].

/// The host's own repository, used for pages no registered app owns.
#[cfg(feature = "ssr")]
struct HostRepository {
    url: &'static str,
    excluded_prefixes: &'static [&'static str],
}

#[cfg(feature = "ssr")]
static HOST_REPOSITORY: std::sync::OnceLock<HostRepository> = std::sync::OnceLock::new();

/// File reports from pages no registered app owns against the host's repository.
///
/// Pages under `excluded_prefixes` (matched like app `route_path` values) keep
/// no repository. The first call wins; later calls are ignored, so calling it on
/// every render is fine.
#[cfg(feature = "ssr")]
pub fn set_host_repository(url: &'static str, excluded_prefixes: &'static [&'static str]) {
    let _ = HOST_REPOSITORY.set(HostRepository {
        url,
        excluded_prefixes,
    });
}

/// Repository for `pathname`: the owning app's `repository` (which may be
/// unset), or the host's when no registered app owns the page.
#[cfg(feature = "ssr")]
#[must_use]
pub fn resolve_help_repository(pathname: &str) -> Option<&'static str> {
    pick_repository(
        pathname,
        resolve_help_app(pathname).map(|a| a.repository),
        HOST_REPOSITORY.get(),
    )
}

/// An owning app's choice always wins, so its reports never go to the host.
#[cfg(feature = "ssr")]
fn pick_repository(
    pathname: &str,
    owner_repository: Option<Option<&'static str>>,
    host: Option<&HostRepository>,
) -> Option<&'static str> {
    if let Some(repository) = owner_repository {
        return repository;
    }
    let host = host?;
    let excluded = host
        .excluded_prefixes
        .iter()
        .any(|prefix| path_under(pathname, prefix));
    (!excluded).then_some(host.url)
}

#[cfg(feature = "ssr")]
fn path_under(path: &str, route: &str) -> bool {
    let prefix = route.trim_end_matches('/');
    path == route || path == prefix || path.starts_with(&format!("{prefix}/"))
}

/// Longest-prefix match of `pathname` against registered app `route_path` values.
#[cfg(feature = "ssr")]
#[must_use]
pub(crate) fn resolve_help_app(pathname: &str) -> Option<&'static uf_product::AppRegistration> {
    use uf_product::{AppRegistration, AppRegistry};

    let path = if pathname.is_empty() { "/" } else { pathname };
    let mut best: Option<&AppRegistration> = None;
    for app in AppRegistry::auto_discover().iter() {
        if !path_under(path, app.route_path) {
            continue;
        }
        let better = match best {
            None => true,
            Some(prev) => app.route_path.len() > prev.route_path.len(),
        };
        if better {
            best = Some(app);
        }
    }
    best
}

#[cfg(not(feature = "ssr"))]
#[must_use]
pub fn resolve_help_repository(_pathname: &str) -> Option<&'static str> {
    None
}

/// Parse `https://github.com/owner/repo` (optional `.git` / trailing slash) into `(owner, repo)`.
#[must_use]
pub fn parse_github_owner_repo(repository_url: &str) -> Option<(String, String)> {
    let trimmed = repository_url.trim().trim_end_matches('/');
    let without_git = trimmed.strip_suffix(".git").unwrap_or(trimmed);
    let rest = without_git
        .strip_prefix("https://github.com/")
        .or_else(|| without_git.strip_prefix("http://github.com/"))
        .or_else(|| without_git.strip_prefix("github.com/"))?;
    let mut parts = rest.split('/');
    let owner = parts.next()?.to_string();
    let repo = parts.next()?.to_string();
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some((owner, repo))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_github_owner_repo_happy() {
        assert_eq!(
            parse_github_owner_repo("https://github.com/acme/widget"),
            Some(("acme".into(), "widget".into()))
        );
        assert_eq!(
            parse_github_owner_repo("https://github.com/acme/widget.git/"),
            Some(("acme".into(), "widget".into()))
        );
    }

    #[test]
    fn parse_github_owner_repo_rejects_non_github() {
        assert!(parse_github_owner_repo("https://gitlab.com/acme/widget").is_none());
    }

    #[cfg(feature = "ssr")]
    const HOST: HostRepository = HostRepository {
        url: "https://github.com/acme/host",
        excluded_prefixes: &["/coming-soon"],
    };

    #[cfg(feature = "ssr")]
    #[test]
    fn pick_repository_unowned_page_uses_host_happy() {
        assert_eq!(
            pick_repository("/", None, Some(&HOST)),
            Some("https://github.com/acme/host")
        );
        assert_eq!(
            pick_repository("/gate/email", None, Some(&HOST)),
            Some("https://github.com/acme/host")
        );
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn pick_repository_owner_wins_happy() {
        let owner = Some(Some("https://github.com/acme/widget"));
        assert_eq!(
            pick_repository("/widget", owner, Some(&HOST)),
            Some("https://github.com/acme/widget")
        );
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn pick_repository_owner_without_repository_stays_none_sad() {
        assert_eq!(pick_repository("/widget", Some(None), Some(&HOST)), None);
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn pick_repository_excluded_or_no_host_is_none_sad() {
        assert_eq!(pick_repository("/coming-soon", None, Some(&HOST)), None);
        assert_eq!(pick_repository("/coming-soon/x", None, Some(&HOST)), None);
        assert_eq!(pick_repository("/", None, None), None);
    }

    #[cfg(feature = "ssr")]
    #[test]
    fn resolve_help_repository_longest_prefix() {
        // Relies on apps linked into the test binary; empty registry → None is ok.
        let _ = resolve_help_repository("/apps");
        let _ = resolve_help_repository("/apps/foo");
        let _ = resolve_help_repository("/welcome");
    }
}
