use cantrip_api::*;
use cantrip_mechanics::{effects, forecast, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[forecast::ability(
        "Forecast \u{2014} {1}{W}, Reveal this creature from your hand: Target creature gains shadow until end of turn. (Activate only during your upkeep and only once each turn.)",
        cost("{1}{W}"),
        &[targets::CREATURE],
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Shadow]).0 }>,
    )],
    ..oracle::SPIRIT_EN_DAL
};
