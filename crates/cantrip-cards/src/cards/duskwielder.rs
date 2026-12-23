use cantrip_api::*;
use cantrip_mechanics::{boast, effects, targets};
use cantrip_oracle as oracle;

/// "Boast — {1}: Target opponent loses 1 life and you gain 1 life." (Activate only if this creature attacked this turn and only
/// once each turn.) The drain is Blood Hustler's `target_player_loses_n_life_you_gain_n` on an opponent; the timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}: Target opponent loses 1 life and you gain 1 life. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}"),
        &[targets::OPPONENT],
        effects::target_player_loses_n_life_you_gain_n::<1>,
    )],
    ..oracle::DUSKWIELDER
};
