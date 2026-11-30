#[path = "../src/color_scheme.rs"]
mod color_scheme;
use std::collections::BTreeMap;

#[test]
fn matches_material_color_utilities_reference() {
    let mut expected = BTreeMap::<(&str, &str, bool, bool), Vec<(&str, &str)>>::new();
    for row in include_str!("fixtures/material-0.3-colors.tsv")
        .lines()
        .filter(|r| !r.starts_with('#'))
    {
        let columns: Vec<_> = row.split('\t').collect();
        assert_eq!(columns.len(), 6);
        expected
            .entry((
                columns[0],
                columns[1],
                columns[2] == "neutral",
                columns[3] == "dark",
            ))
            .or_default()
            .push((columns[4], columns[5]));
    }
    assert_eq!(expected.len(), 256);
    for ((id, seed, neutral, dark), roles) in expected {
        let actual = color_scheme::colors(seed, dark, neutral).unwrap();
        assert_eq!(actual.len(), 31);
        for (role, color) in roles {
            assert_eq!(
                actual
                    .iter()
                    .find(|(r, _)| r == role)
                    .map(|(_, v)| v.as_str()),
                Some(color),
                "{id} dark={dark} {role}"
            );
        }
    }
}
