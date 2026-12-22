use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // No target, not a loyalty ability, and it adds mana: a mana ability (CR 605.1a), untapped rather than tapped for mana
    // (the ruling; CR 106.12 speaks of {T} alone).
    abilities: &[mana_ability(cost("{2}, {Q}"), add_any_color(1), "{2}, {Q}: Add one mana of any color.")],
    ..oracle::PILI_PALA
};
