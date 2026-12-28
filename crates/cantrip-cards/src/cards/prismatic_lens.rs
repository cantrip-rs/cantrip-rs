use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {C}." and "{1}, {T}: Add one mana of any color." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}").and(TAP), add_any_color(1), "{1}, {T}: Add one mana of any color."),
    ],
    ..oracle::PRISMATIC_LENS
};
