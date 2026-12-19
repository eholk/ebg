//! Redirect pages for posts that have moved.
//!
//! A page can list its old URLs under `redirect_from` in its frontmatter:
//!
//! ```yaml
//! redirect_from:
//!   - /blog/2017/12/01/making-a-magical-whereabouts-clock/
//! ```
//!
//! EBG writes a small HTML page at each old URL that sends visitors on to the
//! page's current URL. These are plain files, so they work on any static web
//! server. Search engines treat an immediate refresh like a permanent
//! redirect, and the canonical link tells them which URL to keep.

use std::path::{Path, PathBuf};

use quick_xml::escape::escape;
use tracing::debug;

use crate::{
    index::{PageMetadata, SiteMetadata},
    renderer::RenderedSite,
};

use super::GeneratorError;

/// Writes a redirect page for every `redirect_from` entry in the site.
///
/// It's an error for a redirect to land on a file that already exists, since
/// that would replace a real page.
pub(crate) fn generate_redirects(
    site: &RenderedSite<'_>,
    dest: &Path,
) -> Result<(), GeneratorError> {
    for page in site.all_pages() {
        let target = format!("{}/{}", site.base_url(), page.url());
        for from in page.source.redirect_from() {
            let Some(path) = redirect_path(from) else {
                return Err(GeneratorError::InvalidRedirect {
                    from: from.clone(),
                    page: page.source.source_path().to_path_buf(),
                });
            };
            let path = dest.join(path);
            if path.exists() {
                return Err(GeneratorError::RedirectConflict {
                    from: from.clone(),
                    page: page.source.source_path().to_path_buf(),
                });
            }
            debug!("redirecting {from} to {target}");
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| GeneratorError::CreateDestDir(parent.into(), e))?;
            }
            std::fs::write(&path, redirect_html(&target))
                .map_err(|e| GeneratorError::WriteFile(path, e))?;
        }
    }
    Ok(())
}

/// Returns the file to write for a redirect from the URL path `from`, relative
/// to the output directory, or `None` if `from` isn't a usable path.
///
/// Paths ending in `.html` or `.htm` name the file itself. Anything else is a
/// directory, served from its `index.html`.
fn redirect_path(from: &str) -> Option<PathBuf> {
    let from = from.split(['#', '?']).next()?.trim_start_matches('/');
    let usable_segment = |s: &str| s != "." && s != ".." && !s.contains(['\\', ':']);
    if from.is_empty() || !from.split('/').all(usable_segment) {
        return None;
    }
    let path = Path::new(from);
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("html" | "htm") => Some(path.to_path_buf()),
        _ => Some(path.join("index.html")),
    }
}

fn redirect_html(target: &str) -> String {
    let target = escape(target);
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Redirecting&hellip;</title>
<link rel="canonical" href="{target}">
<meta http-equiv="refresh" content="0; url={target}">
</head>
<body>
<p>This page has moved to <a href="{target}">{target}</a>.</p>
</body>
</html>
"#
    )
}

#[cfg(test)]
mod test {
    use std::path::Path;

    use super::{redirect_html, redirect_path};

    #[test]
    fn directory_redirects_use_index_html() {
        let expected = Path::new("blog/2017/12/01/clock/index.html");
        assert_eq!(
            redirect_path("/blog/2017/12/01/clock/").as_deref(),
            Some(expected)
        );
        assert_eq!(
            redirect_path("/blog/2017/12/01/clock").as_deref(),
            Some(expected)
        );
        assert_eq!(
            redirect_path("blog/2017/12/01/clock/").as_deref(),
            Some(expected)
        );
    }

    #[test]
    fn html_redirects_use_the_file() {
        assert_eq!(
            redirect_path("/old/page.html").as_deref(),
            Some(Path::new("old/page.html"))
        );
    }

    #[test]
    fn rejects_unusable_paths() {
        assert_eq!(redirect_path(""), None);
        assert_eq!(redirect_path("/"), None);
        assert_eq!(redirect_path("/blog/../../etc/"), None);
        assert_eq!(redirect_path("/blog/./x/"), None);
        assert_eq!(redirect_path("/blog\\..\\x/"), None);
        assert_eq!(redirect_path("/C:/x/"), None);
    }

    #[test]
    fn ignores_query_and_fragment() {
        assert_eq!(
            redirect_path("/old/?page=2#top").as_deref(),
            Some(Path::new("old/index.html"))
        );
    }

    #[test]
    fn redirect_page_points_at_target() {
        let html = redirect_html("https://example.com/new/?a=1&b=2");
        let target = "https://example.com/new/?a=1&amp;b=2";
        assert!(html.contains(&format!(r#"<link rel="canonical" href="{target}">"#)));
        assert!(html.contains(&format!(r#"content="0; url={target}""#)));
    }
}
