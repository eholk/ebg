use std::ops::Range;

use chrono::{
    DateTime, FixedOffset, LocalResult, NaiveDate, NaiveDateTime, ParseResult, TimeDelta, TimeZone,
    Utc,
};
use chrono_tz::Tz;
use serde::{Deserialize, Deserializer};
use tracing::trace;

/// A date as written in a post's frontmatter or filename.
///
/// Dates written with an offset (like `2017-11-30T22:18:46-08:00`) name an
/// exact instant. Dates written without one (like `2012-11-27 19:40`, or the
/// date in a post's filename) are wall-clock times, and only become an instant
/// once we know which timezone they were written in. See [`RawDate::resolve`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RawDate {
    Exact(DateTime<FixedOffset>),
    Floating(NaiveDateTime),
}

impl RawDate {
    /// Interprets this date in the timezone `tz`.
    ///
    /// Exact dates keep their instant but are shown in `tz`, so the calendar
    /// date may change. Floating dates keep their wall-clock time.
    pub fn resolve(self, tz: Tz) -> DateTime<Tz> {
        match self {
            RawDate::Exact(date) => date.with_timezone(&tz),
            RawDate::Floating(date) => match tz.from_local_datetime(&date) {
                LocalResult::Single(date) | LocalResult::Ambiguous(date, _) => date,
                // The clocks skipped over this time when daylight saving time
                // started, so move it forward past the gap.
                LocalResult::None => tz
                    .from_local_datetime(&(date + TimeDelta::hours(1)))
                    .earliest()
                    .unwrap_or_else(|| tz.from_utc_datetime(&date)),
            },
        }
    }
}

impl From<NaiveDate> for RawDate {
    fn from(date: NaiveDate) -> Self {
        RawDate::Floating(date.and_hms_opt(0, 0, 0).unwrap())
    }
}

pub fn deserialize_date_opt<'de, D: Deserializer<'de>>(d: D) -> Result<Option<RawDate>, D::Error> {
    let s = <Option<String> as Deserialize>::deserialize(d)?;
    s.as_deref()
        .map(date_from_str)
        .transpose()
        .map_err(serde::de::Error::custom)
}

/// Deserializes a date, reading dates without an offset as UTC.
pub fn deserialize_date<'de, D: Deserializer<'de>>(d: D) -> Result<DateTime<Utc>, D::Error> {
    let date = deserialize_date_opt(d)?;
    Ok(date
        .ok_or_else(|| serde::de::Error::custom("missing date"))?
        .resolve(Tz::UTC)
        .with_timezone(&Utc))
}

fn date_from_str(s: &str) -> ParseResult<RawDate> {
    DateTime::parse_from_rfc3339(s)
        .or_else(|_| DateTime::parse_from_str(s, "%F %T %z"))
        .or_else(|_| DateTime::parse_from_str(s, "%F %R %z"))
        .map(RawDate::Exact)
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%F %T").map(RawDate::Floating))
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%F %R").map(RawDate::Floating))
        .or_else(|_| NaiveDate::parse_from_str(s, "%F").map(RawDate::from))
}

/// Deserializes either a single string or a list of strings.
pub fn deserialize_one_or_many<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(String),
        Many(Vec<String>),
    }
    Ok(match OneOrMany::deserialize(d)? {
        OneOrMany::One(s) => vec![s],
        OneOrMany::Many(v) => v,
    })
}

pub fn deserialize_comma_separated_list<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Vec<String>, D::Error> {
    let s = <&str as Deserialize>::deserialize(d)?;
    Ok(s.split(',').map(|s| s.trim().to_string()).collect())
}

const FRONTMATTER_DELIMITER: &str = "---";

/// Finds either the frontmatter delimiter (`---` starting line by itself)
/// and if found returns a range from the index of the start of the delimiter
/// to the index of the first character after the trailing newline.
pub fn find_frontmatter_delimiter(s: &str) -> Option<Range<usize>> {
    let mut start = 0;
    loop {
        trace!("searching for delimiter in {:?}", &s[start..]);
        if s[start..].starts_with(FRONTMATTER_DELIMITER) {
            break;
        }

        start += s[start..].find('\n')? + 1;
    }

    let remainder = &s[(start + FRONTMATTER_DELIMITER.len())..];
    trace!("clearing whitespace in {remainder:?}");
    for (i, c) in remainder.char_indices() {
        if c == '\n' {
            return Some(start..(start + FRONTMATTER_DELIMITER.len() + i + 1));
        }
        if !c.is_whitespace() {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod test {
    use chrono::{FixedOffset, NaiveDate, TimeZone};
    use chrono_tz::Tz;
    use miette::IntoDiagnostic;

    use super::{RawDate, date_from_str, find_frontmatter_delimiter};

    #[test]
    fn parse_date_with_timezone() -> miette::Result<()> {
        let pdt = FixedOffset::west_opt(7 * 3600).unwrap();

        let date = "2019-10-13T16:06:57-07:00";
        assert_eq!(
            date_from_str(date).into_diagnostic()?,
            RawDate::Exact(pdt.with_ymd_and_hms(2019, 10, 13, 16, 6, 57).unwrap())
        );

        let date = "2016-07-28 20:52:28 -0700";
        assert_eq!(
            date_from_str(date).into_diagnostic()?,
            RawDate::Exact(pdt.with_ymd_and_hms(2016, 7, 28, 20, 52, 28).unwrap())
        );

        let date = "2016-07-28 20:52 -0700";
        assert_eq!(
            date_from_str(date).into_diagnostic()?,
            RawDate::Exact(pdt.with_ymd_and_hms(2016, 7, 28, 20, 52, 0).unwrap())
        );

        Ok(())
    }

    #[test]
    fn parse_legacy_date() -> miette::Result<()> {
        let expected = NaiveDate::from_ymd_opt(2012, 11, 27)
            .unwrap()
            .and_hms_opt(19, 40, 0)
            .unwrap();
        assert_eq!(
            date_from_str("2012-11-27 19:40").into_diagnostic()?,
            RawDate::Floating(expected)
        );
        Ok(())
    }

    #[test]
    fn parse_date_with_seconds_and_no_offset() -> miette::Result<()> {
        let expected = NaiveDate::from_ymd_opt(2014, 5, 15)
            .unwrap()
            .and_hms_opt(16, 34, 10)
            .unwrap();
        assert_eq!(
            date_from_str("2014-05-15 16:34:10").into_diagnostic()?,
            RawDate::Floating(expected)
        );
        Ok(())
    }

    #[test]
    fn parse_date_only() -> miette::Result<()> {
        assert_eq!(
            date_from_str("2012-11-27").into_diagnostic()?,
            RawDate::from(NaiveDate::from_ymd_opt(2012, 11, 27).unwrap())
        );
        Ok(())
    }

    #[test]
    fn exact_date_moves_to_local_day() -> miette::Result<()> {
        let date = date_from_str("2017-11-30T22:18:46-08:00").into_diagnostic()?;
        assert_eq!(
            date.resolve(Tz::UTC).date_naive(),
            NaiveDate::from_ymd_opt(2017, 12, 1).unwrap()
        );
        assert_eq!(
            date.resolve(Tz::America__Los_Angeles).date_naive(),
            NaiveDate::from_ymd_opt(2017, 11, 30).unwrap()
        );
        Ok(())
    }

    #[test]
    fn floating_date_keeps_wall_clock_time() -> miette::Result<()> {
        let date = date_from_str("2013-02-11 23:30").into_diagnostic()?;
        assert_eq!(
            date.resolve(Tz::America__New_York).to_rfc3339(),
            "2013-02-11T23:30:00-05:00"
        );
        Ok(())
    }

    #[test]
    fn floating_date_in_dst_gap() -> miette::Result<()> {
        // 2:30am didn't happen in Los Angeles on 2024-03-10.
        let date = date_from_str("2024-03-10 02:30").into_diagnostic()?;
        assert_eq!(
            date.resolve(Tz::America__Los_Angeles).to_rfc3339(),
            "2024-03-10T03:30:00-07:00"
        );
        Ok(())
    }

    #[test]
    fn find_starting_frontmatter_delimiter() {
        assert_eq!(
            find_frontmatter_delimiter("---\n after delimiter"),
            Some(0..4)
        );
    }

    #[test]
    fn find_starting_frontmatter_delimiter_crlf() {
        assert_eq!(
            find_frontmatter_delimiter("---\r\n after delimiter"),
            Some(0..5)
        );
    }

    #[test]
    fn find_middle_frontmatter_delimiter() {
        assert_eq!(
            find_frontmatter_delimiter("before\n---\n after delimiter"),
            Some(7..11)
        );
    }

    #[test]
    fn find_middle_frontmatter_delimiter_crlf() {
        let s = "\r\nbefore\r\n---\r\n after delimiter";
        let delim = find_frontmatter_delimiter(s).unwrap();
        assert_eq!(&s[..(delim.start)], "\r\nbefore\r\n");
        assert_eq!(&s[(delim.end)..], " after delimiter");
    }

    #[test]
    fn find_middle_frontmatter_delimiter_trailing_whitespace() {
        assert_eq!(
            find_frontmatter_delimiter("before\n---   \n after delimiter"),
            Some(7..14)
        );
    }

    #[test]
    fn find_fake_frontmatter_delimiter() {
        assert_eq!(
            find_frontmatter_delimiter("before ---\n after fake delimiter"),
            None
        );
    }

    #[test]
    fn find_no_frontmatter_delimiter() {
        assert_eq!(find_frontmatter_delimiter("before\n after"), None);
    }
}
