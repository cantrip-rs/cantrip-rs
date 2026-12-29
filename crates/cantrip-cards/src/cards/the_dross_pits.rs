use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "This land enters tapped." "{T}: Add {B}." "{1}{B}, {T}, Sacrifice this land: Draw a card."
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        lands::sacrifice_to_draw(cost("{1}{B}, {T}"), "{1}{B}, {T}, Sacrifice this land: Draw a card."),
    ],
    ..oracle::THE_DROSS_PITS
};
