//! A default `robots.txt`.

use crate::index::SiteMetadata;

use super::sitemap::SITEMAP_PATH;

/// Returns a `robots.txt` that allows all crawlers and, if the site has a base
/// URL, points them at the sitemap.
///
/// Sites that need something different can include their own `robots.txt`
/// in `content`, which is used instead.
pub(crate) fn robots_txt(site: &impl SiteMetadata) -> String {
    let mut robots = String::from("User-agent: *\nAllow: /\n");
    // Crawlers need an absolute sitemap URL, so leave it out without one.
    if site.base_url().starts_with("http") {
        robots.push_str(&format!("\nSitemap: {}/{SITEMAP_PATH}\n", site.base_url()));
    }
    robots
}

#[cfg(test)]
mod test {
    use super::robots_txt;
    use crate::index::SiteIndex;

    #[test]
    fn robots_without_url() {
        assert_eq!(
            robots_txt(&SiteIndex::default()),
            "User-agent: *\nAllow: /\n"
        );
    }
}
