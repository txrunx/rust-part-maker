//! Exact money. Amounts are whole numbers of the smallest unit (cents), never fractions.


/// Currency codes offered, with the number of decimals each one uses.
pub const CURRENCIES: [(&str, u32); 34] = [
    ("AED", 2), ("AUD", 2), ("BGN", 2), ("BHD", 3), ("BRL", 2), ("CAD", 2), ("CHF", 2), ("CNY", 2), ("CZK", 2),
    ("DKK", 2), ("EGP", 2), ("EUR", 2), ("GBP", 2), ("HKD", 2), ("HUF", 2), ("IDR", 2), ("ILS", 2), ("INR", 2),
    ("JPY", 0), ("KES", 2), ("KRW", 0), ("KWD", 3), ("MXN", 2), ("MYR", 2), ("NGN", 2), ("NOK", 2), ("NZD", 2),
    ("PLN", 2), ("SAR", 2), ("SEK", 2), ("SGD", 2), ("TRY", 2), ("USD", 2), ("ZAR", 2),
];

pub fn decimals(currency: &str) -> Option<u32> {
    CURRENCIES.iter().find(|(code, _)| *code == currency).map(|(_, decimals)| *decimals)
}

/// Shows a whole number with its decimals: 150 with 2 is "1.50".
pub fn plain(value: i64, decimals: u32) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let digits = format!("{:0>width$}", value.unsigned_abs(), width = decimals as usize + 1);
    let (whole, part) = digits.split_at(digits.len() - decimals as usize);
    if decimals == 0 { format!("{sign}{whole}") } else { format!("{sign}{whole}.{part}") }
}

/// "EUR 1,234.50"
pub fn show(value: i64, currency: &str) -> String {
    format!("{currency} {}", grouped(value, currency))
}

/// "1,234.50". Rupees are grouped the Indian way: "1,23,456.00".
pub fn grouped(value: i64, currency: &str) -> String {
    let text = plain(value, decimals(currency).unwrap_or(2));
    let (sign, text) = text.strip_prefix('-').map_or(("", text.as_str()), |rest| ("-", rest));
    let (whole, part) = text.split_at(text.find('.').unwrap_or(text.len()));
    let mut grouped = String::new();
    for (i, digit) in whole.chars().enumerate() {
        let left = whole.len() - i;
        let split = if currency == "INR" { left == 3 || (left > 3 && left % 2 == 1) } else { left % 3 == 0 };
        if i > 0 && split {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{sign}{grouped}{part}")
}

