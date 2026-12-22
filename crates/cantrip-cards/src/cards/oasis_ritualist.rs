use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        mana_ability(
            cost("{T}").and(EXERT),
            add_any_color(2),
            "{T}, Exert this creature: Add two mana of any one color. (An exerted creature won't untap during your next untap step.)",
        ),
    ],
    ..oracle::OASIS_RITUALIST
};
