use cantrip_api::*;
use cantrip_mechanics::{mana, triggers};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d), "{T}: Add {G}." (CR 605.1a) and the cycling ability (CR 702.29a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        triggers::cycling(mana("{G}"), "Cycling {G} ({G}, Discard this card: Draw a card.)"),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::TRANQUIL_THICKET
};
