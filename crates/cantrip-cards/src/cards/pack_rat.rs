use cantrip_api::*;
use cantrip_mechanics::{copy, lands};
use cantrip_oracle as oracle;

/// Its power and toughness are defined by the Rats its controller controls, itself included, in every zone (CR 604.3, 208.2a). The copy is
/// of this creature, as it last was if it has left (CR 608.2h), and counts the Rats for itself.
pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_subtype_you_control::<{ lands::sub(Subtype::Rat) }>,
        "Pack Rat's power and toughness are each equal to the number of Rats you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[ability(
        cost("{2}{B}").and(discard_cards(1)),
        |g, item| copy::create_token_copy_of_it(g, item, |_, copy| copy),
        "{2}{B}, Discard a card: Create a token that's a copy of this creature.",
    )],
    ..oracle::PACK_RAT
};
