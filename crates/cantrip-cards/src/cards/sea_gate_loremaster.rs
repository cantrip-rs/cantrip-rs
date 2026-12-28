use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "{T}: Draw a card for each Ally you control." (CR 602.2, 121.2, 608.2h): the Loremaster is itself an Ally, so it counts while it is
/// still on the battlefield.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::draw_a_card_for_each_of_subtype_you_control::<{ lands::sub(Subtype::Ally) }>,
        "{T}: Draw a card for each Ally you control.",
    )],
    ..oracle::SEA_GATE_LOREMASTER
};
