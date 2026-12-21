use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct PostMetadata {
    pub title: String,
    pub subtitle: Option<String>,
    pub slug: Option<String>,
    pub date: Option<Timestamp>,
}

impl PostMetadata {
    pub fn get_friendly_date(&self) -> Option<String> {
        self.date
            .as_ref()
            .map(|date| date.strftime("%e-%b-%Y").to_string())
    }

    pub fn get_html_time_datetime(&self) -> Option<String> {
        self.date
            .as_ref()
            .map(|date| date.strftime("%Y-%m-%dT%H:%MZ").to_string())
    }

    pub fn get_rfc2822_datetime(&self) -> Option<String> {
        self.date
            .as_ref()
            .map(|date| date.strftime("%a, %-d %b %Y %H:%M:%S +0000").to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::PostMetadata;

    fn metadata(date: &str) -> PostMetadata {
        serde_norway::from_str(&format!("title: Test\ndate: {date}\n")).unwrap()
    }

    #[test]
    fn preserves_date_formats() {
        let two_digit_day = metadata("2009-05-18T10:33:45Z");
        assert_eq!(
            two_digit_day.get_friendly_date().as_deref(),
            Some("18-May-2009")
        );
        assert_eq!(
            two_digit_day.get_html_time_datetime().as_deref(),
            Some("2009-05-18T10:33Z")
        );
        assert_eq!(
            two_digit_day.get_rfc2822_datetime().as_deref(),
            Some("Mon, 18 May 2009 10:33:45 +0000")
        );

        let single_digit_day = metadata("2025-09-07T06:26:15Z");
        assert_eq!(
            single_digit_day.get_friendly_date().as_deref(),
            Some(" 7-Sep-2025")
        );
        assert_eq!(
            single_digit_day.get_html_time_datetime().as_deref(),
            Some("2025-09-07T06:26Z")
        );
        assert_eq!(
            single_digit_day.get_rfc2822_datetime().as_deref(),
            Some("Sun, 7 Sep 2025 06:26:15 +0000")
        );
    }
}
