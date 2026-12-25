use cantrip_api::*;
use cantrip_mechanics::{effects, forecast, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::TAPPED_CREATURE], effects::exile_first_target),
    abilities: &[forecast::ability(
        "Forecast \u{2014} {2}{W}, Reveal this card from your hand: Tap target untapped creature. (Activate this ability only during your upkeep and only once each turn.)",
        cost("{2}{W}"),
        &[targets::UNTAPPED_CREATURE],
        effects::tap_targets,
    )],
    ..oracle::PIERCING_RAYS
};
