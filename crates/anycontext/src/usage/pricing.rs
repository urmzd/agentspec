//! Per-model token prices, used to estimate what a session cost.
//!
//! The built-in table covers Claude models, from
//! https://platform.claude.com/docs/en/about-claude/pricing, and OpenAI
//! models, from https://developers.openai.com/api/docs/pricing.
//! A model missing from both is still counted, and `~/.agents/pricing.yml`
//! can add or override any model.
//!
//! ```yaml
//! # ~/.agents/pricing.yml: USD per million tokens, keyed by model id prefix
//! gemini-3-flash:
//!   input: 0.5
//!   output: 3
//!   cache_read: 0.05
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::config;

/// USD per million tokens.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Rates {
    pub input: f64,
    pub output: f64,
    /// Defaults to 0.1x input when a pricing file leaves it out.
    #[serde(default)]
    pub cache_read: Option<f64>,
    /// 5-minute cache write. Defaults to 1.25x input.
    #[serde(default)]
    pub cache_write_5m: Option<f64>,
    /// 1-hour cache write. Defaults to 2x input.
    #[serde(default)]
    pub cache_write_1h: Option<f64>,
}

impl Rates {
    const fn new(input: f64, cw5m: f64, cw1h: f64, read: f64, output: f64) -> Self {
        Self {
            input,
            output,
            cache_read: Some(read),
            cache_write_5m: Some(cw5m),
            cache_write_1h: Some(cw1h),
        }
    }

    fn read(&self) -> f64 {
        self.cache_read.unwrap_or(self.input * 0.1)
    }

    fn write_5m(&self) -> f64 {
        self.cache_write_5m.unwrap_or(self.input * 1.25)
    }

    fn write_1h(&self) -> f64 {
        self.cache_write_1h.unwrap_or(self.input * 2.0)
    }
}

/// A model's rates, with a second tier for long prompts where one applies.
#[derive(Debug, Clone, Copy)]
struct Price {
    base: Rates,
    /// Prompts over this many tokens (input + cache read + cache write) pay
    /// `long` instead of `base`.
    long: Option<(u64, Rates)>,
    /// Match only the id itself or a dated snapshot (`-2025-04-14`), not any
    /// longer id. OpenAI names siblings by suffix (`gpt-4.1-nano`), so a
    /// plain prefix would price them at the wrong rates.
    exact: bool,
}

/// The token counts of one request, as the cost formula needs them.
#[derive(Debug, Clone, Copy, Default)]
pub struct Billable {
    pub input: u64,
    pub cache_read: u64,
    pub cache_write_5m: u64,
    pub cache_write_1h: u64,
    pub output: u64,
    pub web_searches: u64,
    /// Fast mode: 2x every token price.
    pub fast: bool,
    /// US-only inference (`inference_geo: "us"`): 1.1x every token price.
    pub geo_us: bool,
}

const WEB_SEARCH_USD: f64 = 0.01;

/// OpenAI's long-context tier: prompts over this many input tokens pay the
/// long rates for the whole request.
const OPENAI_LONG_CONTEXT: u64 = 272_000;

/// OpenAI rates: input, cached input and output, short then long context.
/// Codex logs no cache writes, so a write costs plain input.
fn openai(short: [f64; 3], long: [f64; 3]) -> Price {
    Price {
        long: Some((OPENAI_LONG_CONTEXT, openai_rates(long))),
        ..openai_flat(short)
    }
}

/// OpenAI rates for a model with one price at every prompt length.
fn openai_flat(rates: [f64; 3]) -> Price {
    Price {
        base: openai_rates(rates),
        long: None,
        exact: true,
    }
}

/// A model with no cached-input price bills cached tokens as plain input.
fn openai_rates([input, cached, output]: [f64; 3]) -> Rates {
    Rates::new(input, input, input, cached, output)
}

/// Built-in prices from the official pricing pages, by model id prefix.
fn builtin() -> Vec<(&'static str, Price)> {
    let p = |r: Rates| Price {
        base: r,
        long: None,
        exact: false,
    };
    vec![
        (
            "claude-fable-5-2",
            p(Rates::new(8.0, 10.0, 16.0, 0.20, 40.0)),
        ),
        (
            "claude-mythos-5-2",
            p(Rates::new(8.0, 10.0, 16.0, 0.20, 40.0)),
        ),
        (
            "claude-fable-5-1",
            p(Rates::new(10.0, 12.5, 20.0, 0.25, 50.0)),
        ),
        (
            "claude-mythos-5-1",
            p(Rates::new(10.0, 12.5, 20.0, 0.25, 50.0)),
        ),
        ("claude-fable-5", p(Rates::new(10.0, 12.5, 20.0, 1.0, 50.0))),
        (
            "claude-mythos-5",
            p(Rates::new(10.0, 12.5, 20.0, 1.0, 50.0)),
        ),
        ("claude-opus-5-5", p(Rates::new(4.0, 5.0, 8.0, 0.20, 20.0))),
        ("claude-opus-5", p(Rates::new(5.0, 6.25, 10.0, 0.50, 25.0))),
        (
            "claude-opus-4-8",
            p(Rates::new(5.0, 6.25, 10.0, 0.50, 25.0)),
        ),
        (
            "claude-opus-4-7",
            p(Rates::new(5.0, 6.25, 10.0, 0.50, 25.0)),
        ),
        (
            "claude-opus-4-6",
            p(Rates::new(5.0, 6.25, 10.0, 0.50, 25.0)),
        ),
        (
            "claude-opus-4-5",
            p(Rates::new(5.0, 6.25, 10.0, 0.50, 25.0)),
        ),
        (
            "claude-opus-4-1",
            p(Rates::new(15.0, 18.75, 30.0, 1.50, 75.0)),
        ),
        (
            "claude-opus-4",
            p(Rates::new(15.0, 18.75, 30.0, 1.50, 75.0)),
        ),
        (
            "claude-sonnet-5-5",
            p(Rates::new(2.0, 2.5, 4.0, 0.10, 10.0)),
        ),
        ("claude-sonnet-5", p(Rates::new(2.0, 2.5, 4.0, 0.20, 10.0))),
        (
            "claude-sonnet-4-6",
            p(Rates::new(3.0, 3.75, 6.0, 0.30, 15.0)),
        ),
        (
            "claude-sonnet-4-5",
            p(Rates::new(3.0, 3.75, 6.0, 0.30, 15.0)),
        ),
        ("claude-sonnet-4", p(Rates::new(3.0, 3.75, 6.0, 0.30, 15.0))),
        (
            "claude-haiku-5-5",
            Price {
                base: Rates::new(0.10, 0.125, 0.20, 0.01, 0.50),
                long: Some((100_000, Rates::new(0.50, 0.625, 1.0, 0.05, 2.50))),
                exact: false,
            },
        ),
        ("claude-haiku-4-5", p(Rates::new(1.0, 1.25, 2.0, 0.10, 5.0))),
        // OpenAI, Standard tier.
        (
            "gpt-6.3-astra",
            openai([8.0, 0.40, 40.0], [16.0, 0.80, 60.0]),
        ),
        (
            "gpt-6.2-astra",
            openai([8.0, 0.40, 40.0], [16.0, 0.80, 60.0]),
        ),
        ("gpt-6.2-sol", openai([2.0, 0.10, 10.0], [4.0, 0.20, 15.0])),
        ("gpt-6.1-terra", openai([1.0, 0.05, 5.0], [2.0, 0.10, 7.5])),
        ("gpt-6.1-sol", openai([2.0, 0.10, 10.0], [4.0, 0.20, 15.0])),
        ("gpt-6-astra", openai([10.0, 1.0, 50.0], [20.0, 2.0, 75.0])),
        ("gpt-6-sol", openai([2.0, 0.20, 10.0], [4.0, 0.40, 15.0])),
        ("gpt-6-luna", openai([0.10, 0.01, 0.50], [0.20, 0.02, 0.75])),
        ("gpt-5.6-sol", openai([5.0, 0.50, 30.0], [10.0, 1.0, 45.0])),
        (
            "gpt-5.6-terra",
            openai([2.0, 0.20, 12.0], [4.0, 0.40, 18.0]),
        ),
        (
            "gpt-5.6-luna",
            openai([0.20, 0.02, 1.20], [0.40, 0.04, 1.80]),
        ),
        ("gpt-5.5", openai([5.0, 0.50, 30.0], [10.0, 1.0, 45.0])),
        (
            "gpt-5.5-pro",
            openai([30.0, 30.0, 180.0], [60.0, 60.0, 270.0]),
        ),
        ("gpt-5.4", openai([2.5, 0.25, 15.0], [5.0, 0.50, 22.5])),
        (
            "gpt-5.4-pro",
            openai([30.0, 30.0, 180.0], [60.0, 60.0, 270.0]),
        ),
        ("gpt-5.4-mini", openai_flat([0.75, 0.075, 4.50])),
        ("gpt-5.4-nano", openai_flat([0.20, 0.02, 1.25])),
        ("gpt-5.3-codex", openai_flat([1.75, 0.175, 14.0])),
        ("gpt-5.2", openai_flat([1.75, 0.175, 14.0])),
        ("gpt-5.2-pro", openai_flat([21.0, 21.0, 168.0])),
        ("gpt-5.1", openai_flat([1.25, 0.125, 10.0])),
        ("gpt-4.1", openai_flat([2.0, 0.50, 8.0])),
        ("gpt-4.1-mini", openai_flat([0.40, 0.10, 1.60])),
        ("gpt-4o", openai_flat([2.50, 1.25, 10.0])),
        ("gpt-4o-mini", openai_flat([0.15, 0.075, 0.60])),
        // Codex auto-review safety checks are free:
        // https://help.openai.com/en/articles/20001106-codex-rate-card
        // Prefix match, so a variant id stays free too.
        ("codex-auto-review", p(Rates::new(0.0, 0.0, 0.0, 0.0, 0.0))),
    ]
}

/// Prices by model id prefix; the longest matching prefix wins.
pub struct PriceBook {
    entries: Vec<(String, Price)>,
}

impl PriceBook {
    /// Built-in prices plus `~/.agents/pricing.yml`, which wins.
    pub fn load() -> Self {
        let mut book = Self::builtin();
        let path = config::agents_base_dir().join("pricing.yml");
        if let Some(overrides) = read_overrides(&path) {
            book.apply(overrides);
        }
        book
    }

    pub fn builtin() -> Self {
        Self {
            entries: builtin()
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        }
    }

    fn apply(&mut self, overrides: BTreeMap<String, Rates>) {
        for (prefix, rates) in overrides {
            let prefix = prefix.to_ascii_lowercase();
            let price = Price {
                base: rates,
                long: None,
                exact: false,
            };
            match self.entries.iter_mut().find(|(k, _)| *k == prefix) {
                // An override keeps how the built-in entry matches, so
                // overriding `gpt-4.1` does not claim `gpt-4.1-nano`.
                Some(slot) => {
                    slot.1 = Price {
                        exact: slot.1.exact,
                        ..price
                    }
                }
                None => self.entries.push((prefix, price)),
            }
        }
    }

    fn lookup(&self, model: &str) -> Option<&Price> {
        let model = normalize(model);
        self.entries
            .iter()
            .filter(|(prefix, price)| {
                if price.exact {
                    matches_snapshot(&model, prefix)
                } else {
                    matches_prefix(&model, prefix)
                }
            })
            .max_by_key(|(prefix, _)| prefix.len())
            .map(|(_, p)| p)
    }

    /// Whether the book has a price for `model`.
    pub fn knows(&self, model: &str) -> bool {
        self.lookup(model).is_some()
    }

    /// Estimated USD for one request, or `None` when the model has no price.
    pub fn cost(&self, model: &str, b: &Billable) -> Option<f64> {
        let price = self.lookup(model)?;
        let prompt = b.input + b.cache_read + b.cache_write_5m + b.cache_write_1h;
        let r = match price.long {
            Some((threshold, long)) if prompt > threshold => long,
            _ => price.base,
        };
        let mut usd = (b.input as f64 * r.input
            + b.cache_read as f64 * r.read()
            + b.cache_write_5m as f64 * r.write_5m()
            + b.cache_write_1h as f64 * r.write_1h()
            + b.output as f64 * r.output)
            / 1_000_000.0;
        if b.fast {
            usd *= 2.0;
        }
        if b.geo_us {
            usd *= 1.1;
        }
        Some(usd + b.web_searches as f64 * WEB_SEARCH_USD)
    }
}

fn read_overrides(path: &Path) -> Option<BTreeMap<String, Rates>> {
    let data = std::fs::read_to_string(path).ok()?;
    match serde_yaml_ng::from_str(&data) {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!("warning: ignoring {}: {e}", path.display());
            None
        }
    }
}

/// Lowercase and drop provider prefixes (`anthropic/`, `us.anthropic.`).
fn normalize(model: &str) -> String {
    let m = model.trim().to_ascii_lowercase();
    let m = m.rsplit('/').next().unwrap_or(&m);
    match m.find("claude-") {
        Some(i) => m[i..].to_string(),
        None => m.to_string(),
    }
}

/// `prefix` matches when the model id is the prefix itself or continues it
/// with a separator, so `claude-opus-5` does not claim `claude-opus-5x`.
fn matches_prefix(model: &str, prefix: &str) -> bool {
    model
        .strip_prefix(prefix)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['-', '@', '[', ':', '.', '_']))
}

/// `id` matches when the model id is `id` itself, optionally with a dated
/// snapshot suffix (`gpt-4.1-2025-04-14`), and then optionally a routing or
/// context tag (`@`, `[`, `:`) that never names a sibling model.
fn matches_snapshot(model: &str, id: &str) -> bool {
    model.strip_prefix(id).is_some_and(|rest| {
        let b = rest.as_bytes();
        let dated = b.len() >= 11
            && b[..11].iter().enumerate().all(|(i, c)| match i {
                0 | 5 | 8 => *c == b'-',
                _ => c.is_ascii_digit(),
            });
        let tail = if dated { &rest[11..] } else { rest };
        tail.is_empty() || tail.starts_with(['@', '[', ':'])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(input: u64, output: u64) -> Billable {
        Billable {
            input,
            output,
            ..Default::default()
        }
    }

    #[test]
    fn longest_prefix_wins() {
        let book = PriceBook::builtin();
        // Opus 5.5 is $4 in, Opus 5 is $5 in.
        let opus55 = book.cost("claude-opus-5-5", &tokens(1_000_000, 0)).unwrap();
        let opus5 = book
            .cost("claude-opus-5-20260101", &tokens(1_000_000, 0))
            .unwrap();
        assert!((opus55 - 4.0).abs() < 1e-9);
        assert!((opus5 - 5.0).abs() < 1e-9);
    }

    #[test]
    fn provider_prefixes_and_suffixes_resolve() {
        let book = PriceBook::builtin();
        assert!(book.knows("us.anthropic.claude-sonnet-4-5-20250929-v1:0"));
        assert!(book.knows("anthropic/claude-haiku-4-5"));
        assert!(book.knows("claude-opus-5-5[1m]"));
        assert!(!book.knows("claude-opus-55"));
    }

    #[test]
    fn cache_fast_and_geo_multipliers_apply() {
        let book = PriceBook::builtin();
        let b = Billable {
            cache_read: 1_000_000,
            cache_write_1h: 1_000_000,
            output: 1_000_000,
            ..Default::default()
        };
        // Opus 5.5: 0.20 read + 8 write(1h) + 20 out.
        let base = book.cost("claude-opus-5-5", &b).unwrap();
        assert!((base - 28.2).abs() < 1e-9);
        let fast = book
            .cost("claude-opus-5-5", &Billable { fast: true, ..b })
            .unwrap();
        assert!((fast - 56.4).abs() < 1e-9);
        let us = book
            .cost("claude-opus-5-5", &Billable { geo_us: true, ..b })
            .unwrap();
        assert!((us - 31.02).abs() < 1e-9);
    }

    #[test]
    fn haiku_long_prompts_pay_the_higher_tier() {
        let book = PriceBook::builtin();
        let short = book.cost("claude-haiku-5-5", &tokens(100_000, 0)).unwrap();
        let long = book.cost("claude-haiku-5-5", &tokens(100_001, 0)).unwrap();
        assert!((short - 0.01).abs() < 1e-9);
        assert!((long - 100_001.0 * 0.5 / 1e6).abs() < 1e-9);
    }

    #[test]
    fn overrides_add_models_and_default_cache_rates() {
        let mut book = PriceBook::builtin();
        let overrides: BTreeMap<String, Rates> =
            serde_yaml_ng::from_str("gpt-7:\n  input: 2\n  output: 8\n").unwrap();
        book.apply(overrides);
        let b = Billable {
            input: 1_000_000,
            cache_read: 1_000_000,
            output: 1_000_000,
            ..Default::default()
        };
        let usd = book.cost("gpt-7-nova", &b).unwrap();
        assert!((usd - (2.0 + 0.2 + 8.0)).abs() < 1e-9);
    }

    #[test]
    fn overrides_keep_exact_matching() {
        let mut book = PriceBook::builtin();
        let overrides: BTreeMap<String, Rates> =
            serde_yaml_ng::from_str("gpt-4.1:\n  input: 1\n  output: 4\n").unwrap();
        book.apply(overrides);
        assert!((book.cost("gpt-4.1", &tokens(1_000_000, 0)).unwrap() - 1.0).abs() < 1e-9);
        assert!(!book.knows("gpt-4.1-nano"));
        assert!(book.knows("codex-auto-review-mini"));
    }

    #[test]
    fn openai_models_price_cached_input_and_long_context() {
        let book = PriceBook::builtin();
        let short = Billable {
            input: 100_000,
            cache_read: 100_000,
            output: 10_000,
            ..Default::default()
        };
        // gpt-6.3-astra short: 0.1M * 8 + 0.1M * 0.40 + 0.01M * 40.
        let usd = book.cost("gpt-6.3-astra", &short).unwrap();
        assert!((usd - (0.8 + 0.04 + 0.4)).abs() < 1e-9);
        // Over 272k input tokens, the whole request pays the long rates.
        let long = Billable {
            input: 100_000,
            cache_read: 200_000,
            output: 10_000,
            ..Default::default()
        };
        let usd = book.cost("gpt-6.3-astra", &long).unwrap();
        assert!((usd - (1.6 + 0.16 + 0.6)).abs() < 1e-9);
        // gpt-6.2-sol does not borrow gpt-6.2-astra's price.
        let usd = book.cost("gpt-6.2-sol", &short).unwrap();
        assert!((usd - (0.2 + 0.01 + 0.1)).abs() < 1e-9);
        assert_eq!(book.cost("codex-auto-review", &short), Some(0.0));
    }

    #[test]
    fn older_openai_models_and_snapshots_resolve() {
        let book = PriceBook::builtin();
        let b = tokens(1_000_000, 1_000_000);
        let cost = |m: &str| book.cost(m, &b).unwrap();
        assert!((cost("gpt-4.1") - 10.0).abs() < 1e-9);
        assert!((cost("gpt-4.1-2025-04-14") - 10.0).abs() < 1e-9);
        assert!((cost("gpt-4.1-mini") - 2.0).abs() < 1e-9);
        assert!((cost("openai/gpt-4o-mini-2024-07-18") - 0.75).abs() < 1e-9);
        assert!((cost("gpt-5.4-mini") - 5.25).abs() < 1e-9);
        // Short context: 0.1M * 0.20 in + 0.1M * 1.20 out.
        let short = tokens(100_000, 100_000);
        assert!((book.cost("gpt-5.6-luna", &short).unwrap() - 0.14).abs() < 1e-9);
        // Siblings the pricing page does not list stay unpriced instead of
        // borrowing a parent's rates.
        assert!(!book.knows("gpt-4.1-nano"));
        assert!(!book.knows("gpt-4o-transcribe"));
        assert!(!book.knows("gpt-5.2-codex"));
        assert!(!book.knows("gpt-5.1-codex-mini"));
        assert!(!book.knows("gpt-5"));
        // Routing and context tags are not siblings.
        assert!(book.knows("openai/gpt-6-sol:online"));
        assert!(book.knows("gpt-4.1-2025-04-14@azure"));
        assert!(!book.knows("gpt-4.1-2025-04-14-nano"));
    }

    #[test]
    fn openai_pro_models_bill_cached_tokens_as_input() {
        let book = PriceBook::builtin();
        let b = Billable {
            cache_read: 100_000,
            ..Default::default()
        };
        assert!((book.cost("gpt-5.5-pro", &b).unwrap() - 3.0).abs() < 1e-9);
        // Over 272k, gpt-5.4 pays its long rates for the whole request.
        let long = tokens(300_000, 0);
        assert!((book.cost("gpt-5.4", &long).unwrap() - 1.5).abs() < 1e-9);
    }

    #[test]
    fn web_searches_cost_a_cent() {
        let book = PriceBook::builtin();
        let b = Billable {
            web_searches: 3,
            ..Default::default()
        };
        assert!((book.cost("claude-sonnet-5-5", &b).unwrap() - 0.03).abs() < 1e-9);
    }
}
