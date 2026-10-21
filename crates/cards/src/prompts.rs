use std::ops::RangeInclusive;

pub struct Stratum { pub number: u8, pub name: &'static str, pub slug: &'static str }

pub const STRATA: [Stratum; 10] = [
    Stratum { number: 1, name: "Lowlands", slug: "lowlands" },
    Stratum { number: 2, name: "Marches", slug: "marches" },
    Stratum { number: 3, name: "Lakes and the North", slug: "lakes-north" },
    Stratum { number: 4, name: "Deep Woods", slug: "deep-woods" },
    Stratum { number: 5, name: "Bloom", slug: "bloom" },
    Stratum { number: 6, name: "Iron and Ice", slug: "iron-ice" },
    Stratum { number: 7, name: "Old Works", slug: "old-works" },
    Stratum { number: 8, name: "Last Charted", slug: "last-charted" },
    Stratum { number: 9, name: "Islands", slug: "islands" },
    Stratum { number: 10, name: "Crown", slug: "crown" },
];

impl Stratum {
    pub fn floors(&self) -> RangeInclusive<u8> { (self.number - 1) * 10 + 1..=self.number * 10 }

    pub fn of_floor(floor: u8) -> &'static Stratum { &STRATA[usize::from((floor - 1) / 10)] }

    pub fn numbered(number: u8) -> Result<&'static Stratum, String> {
        STRATA.iter().find(|stratum| stratum.number == number).ok_or_else(|| format!("unknown stratum {number}; the strata are 1 to {}", STRATA.len()))
    }
}

pub fn fill(template: &str, values: &[(&str, String)]) -> Result<String, String> {
    let mut out = String::with_capacity(template.len());
    let mut used = vec![false; values.len()];
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        out.push_str(&rest[..open]);
        let after = &rest[open + 2..];
        let close = after.find("}}").ok_or_else(|| "the template has a `{{` that is never closed".to_owned())?;
        let name = &after[..close];
        let at = values.iter().position(|(known, _)| *known == name).ok_or_else(|| format!("the template has {{{{{name}}}}} and nothing to fill it with"))?;
        used[at] = true;
        out.push_str(&values[at].1);
        rest = &after[close + 2..];
    }
    out.push_str(rest);
    match used.iter().position(|used| !used) {
        Some(at) => Err(format!("the template has no {{{{{}}}}}", values[at].0)),
        None => Ok(out),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_that_looks_like_a_placeholder_is_left_as_written() {
        assert_eq!(fill("{{A}} and {{B}} and {{A}}", &[("A", "{{B}}".to_owned()), ("B", "b".to_owned())]).unwrap(), "{{B}} and b and {{B}}");
    }

    #[test]
    fn a_template_and_its_values_must_agree() {
        assert!(fill("{{A}} {{C}}", &[("A", String::new())]).unwrap_err().contains("{{C}}"));
        assert!(fill("{{A}}", &[("A", String::new()), ("B", String::new())]).unwrap_err().contains("no {{B}}"));
        assert!(fill("{{A", &[("A", String::new())]).unwrap_err().contains("never closed"));
    }

    #[test]
    fn floors_belong_to_ten_strata_of_ten() {
        assert_eq!(Stratum::numbered(3).unwrap().floors(), 21..=30);
        assert_eq!(Stratum::numbered(10).unwrap().floors(), 91..=100);
        assert_eq!(Stratum::of_floor(100).slug, "crown");
        assert_eq!(Stratum::of_floor(10).slug, "lowlands");
        assert_eq!(Stratum::of_floor(11).slug, "marches");
        assert!(Stratum::numbered(0).is_err() && Stratum::numbered(11).is_err());
    }
}
