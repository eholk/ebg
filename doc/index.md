---
layout: page
---

# Eric's Blog Generator

This site describes how to use Eric's Blog Generator (EBG).
It also serves as an example site generated using Eric's Blog Generator.

## Getting Started - Configuration

EBG expects each page to have a configuration file called `Site.toml`.
This file provides basic information, like what files to process.

Here is an example:

```toml
title = "My Awesome Web Site"

content = [
    "images",
    "index.md",
    "style.css",
]
```

For more detail about `Site.toml`, see [Site Configuration](site-config.md).

## Anatomy of a Page and Post

Pages may be written as HTML or Markdown.

## Features

- [Categories](categories.md) - Group posts by topic and generate category pages

Additional information is specified in YAML frontmatter.
A simple HTML page would look something like this:

```html
---
title: Sample Page
---

<p>This is a sample page.</p>
```

The lines between the `---` are the frontmatter.
The remainder of the post comes afterwards.

For Markdown files, these are converted to HTML, while HTML content is rendered unchanged into the site template.
After rendering, site macros are expanded.

### Post dates and timezones

A post's date comes from the `date` field in its frontmatter, or else from the
start of its filename (`2023-01-24-hello-world.md`). The date also forms the
post's URL, as in `/blog/2023/01/24/hello-world/`.

Dates can be written with or without a UTC offset:

```yaml
date: 2017-11-30T22:18:46-08:00   # an exact moment
date: 2017-11-30 22:18           # a time on the local clock
date: 2017-11-30
```

EBG shows every date in the site's timezone, set with `timezone` in
[`Site.toml`](site-config.md), or UTC if it isn't set. A date without an offset
is read as a time in that timezone. A date with an offset is converted to it,
so a post written late in the evening in California shows the next day's date
when the timezone is UTC.

A post written somewhere else can give its own timezone:

```yaml
date: 2013-02-11 23:30
timezone: America/New_York
```

Changing a timezone can change post URLs, so add redirects for any posts whose
URLs move (see below).

### Redirects

When a page's URL changes, list its old URLs in `redirect_from` so links to
them keep working:

```yaml
redirect_from:
  - /blog/2017/12/01/making-a-magical-whereabouts-clock/
```

A single URL can also be given on its own line, as in
`redirect_from: /old-about/`.

EBG writes a small page at each old URL that sends readers on to the current
one. These are plain HTML files, so they work on any static web server, and
search engines treat them as permanent redirects. A redirect that would replace
another page is an error.

### `robots.txt`

EBG writes a `robots.txt` that allows all crawlers and points them to the
sitemap. To use your own, add a `robots.txt` to the site and list it in
`content`.

### Markdown

Markdown files are converted to HTML using [Pulldown][pulldown].
Some extensions are enabled by default, such as footnotes.[^exfootnote]

[pulldown]: https://crates.io/crates/pulldown-cmark

[^exfootnote]: Footnotes are rendered like this.

## Themes

See [Themes](themes.md).

## Wayback Machine

EBG has the ability to automatically archive any external links to the Internet Archive's Wayback Machine.
The site will then include links to both the original location and the archived copy.

For more information, see our documentation on the [Wayback feature](wayback.md).
