use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d) and "{T}: Add {R} or {G}." (CR 605.1a). "{2}{R}{G}, {T}, Sacrifice this land: Draw a card."
/// (CR 701.21a, 602.1): the sacrifice is part of the cost, paid as the ability is activated.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Red, Color::Green]), "{T}: Add {R} or {G}."),
        lands::sacrifice_to_draw(cost("{2}{R}{G}, {T}"), "{2}{R}{G}, {T}, Sacrifice this land: Draw a card."),
    ],
    ..oracle::RACERS_RING
};
