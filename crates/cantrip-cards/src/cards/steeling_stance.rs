use cantrip_api::*;
use cantrip_mechanics::{effects, forecast, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get::<1, 1>),
    abilities: &[forecast::ability(
        "Forecast \u{2014} {W}, Reveal this card from your hand: Target creature gets +1/+1 until end of turn. (Activate only during your upkeep and only once each turn.)",
        cost("{W}"),
        &[targets::CREATURE],
        effects::target_creature_gets::<1, 1>,
    )],
    ..oracle::STEELING_STANCE
};
