use std::fmt::Write;

pub enum Rule {
    Style(&'static str, &'static [(&'static str, &'static str)]),
    Group(&'static str, &'static [Rule]),
}
pub fn rules(css: &mut String, rules: &[Rule]) {
    for rule in rules {
        match rule {
            Rule::Style(selector, declarations) => {
                writeln!(css, "{selector} {{").unwrap();
                for (property, value) in *declarations {
                    writeln!(css, "  {property}: {value};").unwrap();
                }
            }
            Rule::Group(condition, children) => {
                writeln!(css, "{condition} {{").unwrap();
                self::rules(css, children);
            }
        }
        css.push_str("}\n");
    }
}
