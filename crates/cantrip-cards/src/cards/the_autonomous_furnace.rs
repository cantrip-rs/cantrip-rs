use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d) and "{T}: Add {R}." (CR 605.1a), then "{1}{R}, {T}, Sacrifice this land: Draw a card."
/// (CR 701.21a, 602.1): the sacrifice is part of the cost, paid as the ability is activated.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        lands::sacrifice_to_draw(cost("{1}{R}, {T}"), "{1}{R}, {T}, Sacrifice this land: Draw a card."),
    ],
    ..oracle::THE_AUTONOMOUS_FURNACE
};
