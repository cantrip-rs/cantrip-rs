use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_cards_in_your_hand,
        "Maro's power and toughness are each equal to the number of cards in your hand.",
    )
    .lost_pt(0, 0),
    ],
    ..oracle::MARO
};
