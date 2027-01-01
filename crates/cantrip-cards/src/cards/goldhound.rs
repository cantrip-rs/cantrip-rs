use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}, Sacrifice this creature: Add one mana of any color." (CR 605.1a): a creature, so its {T} waits for it to have been
/// under its controller's control since their most recent turn began (CR 302.6).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP.and(SACRIFICE_THIS), add_any_color(1), "{T}, Sacrifice this creature: Add one mana of any color.")],
    ..oracle::GOLDHOUND
};
