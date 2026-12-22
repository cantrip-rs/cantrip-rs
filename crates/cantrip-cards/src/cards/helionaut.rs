use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        mana_ability(
            cost("{1}").and(TAP),
            add_any_color(1),
            "{1}, {T}: Add one mana of any color.",
        ),
    ],
    ..oracle::HELIONAUT
};
