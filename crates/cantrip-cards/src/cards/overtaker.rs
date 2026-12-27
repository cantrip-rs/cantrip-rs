use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{U}, {T}").and(discard_cards(1)),
        effects::untap_gain_control_and_haste_until_end_of_turn,
        "{3}{U}, {T}, Discard a card: Untap target creature and gain control of it until end of turn. That creature gains haste until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::OVERTAKER
};
