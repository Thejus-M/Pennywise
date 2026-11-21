//! Calendar feed of card due dates (BC8): `/api/calendar.ics?token=…`, for a
//! phone or desktop calendar to subscribe to. A calendar app cannot log in,
//! so a secret token in the URL guards it instead; rotating the token cuts
//! off every old subscription. Amounts stay out unless the user turns them on.

use serde_json::Value;

/// A bank's money text ("₹ 12,223.04", "- ₹3,779.00") as rupees; "" is 0.
fn money(v: &Value) -> f64 {
    let s = v.as_str().unwrap_or("");
    let neg = s.trim_start().starts_with('-');
    let digits: String = s.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    let n = digits.parse::<f64>().unwrap_or(0.0);
    if neg { -n } else { n }
}

/// What the bill still asks for: the same rule as the widget's billParts
/// (outstanding minus this cycle's spend, settled or not).
pub fn pay_now(card: &Value) -> f64 {
    let outstanding = money(&card["total_outstanding"]);
    let has_breakdown = card["last_statement_amount"].as_str().is_some_and(|s| !s.is_empty());
    let next = if has_breakdown { money(&card["unbilled_purchases"]) } else { money(&card["unbilled_amount"]) }
        + money(&card["unsettled_amount"]);
    let mut pay = ((outstanding - next) * 100.0).round() / 100.0;
    if card["payment_status"].as_str().is_some_and(|s| s.eq_ignore_ascii_case("PAID")) {
        pay = pay.min(0.0);
    }
    pay
}

/// Indian digit grouping, whole rupees: 1234567 → "12,34,567".
fn grouped(n: f64) -> String {
    let s = (n.round() as i64).abs().to_string();
    if s.len() <= 3 {
        return s;
    }
    let (head, tail) = s.split_at(s.len() - 3);
    let mut out = String::new();
    for (i, c) in head.chars().enumerate() {
        if i > 0 && (head.len() - i) % 2 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    format!("{out},{tail}")
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace('\n', "\\n")
}

/// The feed: one all-day event per card bill still to pay, with a reminder
/// the day before. `stamp` is the DTSTAMP (UTC, `YYYYMMDDTHHMMSSZ`).
pub fn ics(snapshot: &Value, with_amounts: bool, stamp: &str) -> String {
    let mut out = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".into(),
        "PRODID:-//penniwise//bills//EN".into(),
        "CALSCALE:GREGORIAN".into(),
        "X-WR-CALNAME:penniwise bills".into(),
        "REFRESH-INTERVAL;VALUE=DURATION:PT6H".into(),
    ];
    let marked = &snapshot["bills"];
    for card in snapshot["cardOverviews"].as_array().into_iter().flatten() {
        let (Some(last4), Some(due)) = (card["last4"].as_str(), card["dueDate"].as_str()) else { continue };
        if due.len() != 10 || marked[last4]["markedPaid"].as_bool() == Some(true) {
            continue;
        }
        let pay = pay_now(card);
        if pay <= 0.0 {
            continue;
        }
        let bank = card["bank"].as_str().unwrap_or("Card");
        let day = due.replace('-', "");
        let mut summary = format!("{bank} ••{last4} card bill due");
        if with_amounts {
            summary.push_str(&format!(" · ₹{}", grouped(pay)));
        }
        out.extend([
            "BEGIN:VEVENT".to_string(),
            format!("UID:pw-due-{last4}-{day}@penniwise"),
            format!("DTSTAMP:{stamp}"),
            format!("DTSTART;VALUE=DATE:{day}"),
            format!("SUMMARY:{}", escape(&summary)),
            "TRANSP:TRANSPARENT".into(),
            "BEGIN:VALARM".into(),
            "ACTION:DISPLAY".into(),
            format!("DESCRIPTION:{}", escape(&summary)),
            "TRIGGER:-PT15H".into(),
            "END:VALARM".into(),
            "END:VEVENT".into(),
        ]);
    }
    out.push("END:VCALENDAR".into());
    out.join("\r\n") + "\r\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn snap() -> Value {
        json!({
            "cardOverviews": [
                {"last4": "0220", "bank": "HDFC", "dueDate": "2026-12-02", "total_outstanding": "₹ 12,060.00",
                 "last_statement_amount": "₹ 10,930.00", "unbilled_purchases": "₹ 1,130.00", "unsettled_amount": ""},
                {"last4": "5896", "bank": "SBI", "dueDate": "2026-11-21", "total_outstanding": "₹ 0.00"},
                {"last4": "7462", "bank": "HDFC", "dueDate": "2026-12-02", "total_outstanding": "₹ 500.00", "unbilled_amount": ""}
            ],
            "bills": {"7462": {"markedPaid": true}}
        })
    }

    #[test]
    fn one_event_per_unpaid_bill_and_no_amounts_by_default() {
        let text = ics(&snap(), false, "20261121T000000Z");
        assert_eq!(text.matches("BEGIN:VEVENT").count(), 1);
        assert!(text.contains("DTSTART;VALUE=DATE:20261202"));
        assert!(text.contains("SUMMARY:HDFC ••0220 card bill due\r\n"));
        assert!(!text.contains('₹'));
        assert!(text.ends_with("END:VCALENDAR\r\n"));
    }

    #[test]
    fn amounts_when_turned_on() {
        let text = ics(&snap(), true, "20261121T000000Z");
        assert!(text.contains("SUMMARY:HDFC ••0220 card bill due · ₹10\\,930"));
    }

    #[test]
    fn indian_grouping() {
        assert_eq!(grouped(1234567.4), "12,34,567");
        assert_eq!(grouped(999.0), "999");
        assert_eq!(grouped(10930.0), "10,930");
    }
}
