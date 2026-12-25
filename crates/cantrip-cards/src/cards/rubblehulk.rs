use cantrip_api::*;
use cantrip_mechanics::{bloodrush, effects, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bloodrush::ability(
        mana("{1}{R}{G}"),
        effects::target_creature_gets_plus_x_x_for_lands_you_control,
        "Bloodrush \u{2014} {1}{R}{G}, Discard this card: Target attacking creature gets +X/+X until end of turn, where X is the number of lands you control.",
    )],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_lands_you_control,
        "Rubblehulk's power and toughness are each equal to the number of lands you control.",
    )
    .lost_pt(0, 0)],
    ..oracle::RUBBLEHULK
};
