use cantrip_api::*;
use cantrip_mechanics::{effects, statics, untapped_artifact_you_control};
use cantrip_oracle as oracle;

/// "Leap Strike — During your turn, Shao Jun has flying and first strike." (CR 207.2c, 611.3a, 613.1f) and "Rope Dart — Tap two
/// untapped artifacts you control: Shao Jun deals 1 damage to each opponent." (CR 602.1, 118.3): an artifact creature that
/// just arrived may be tapped, since this is no {T} (the ruling, CR 302.6).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_during_your_turn,
        statics::have_flying_and_first_strike,
        "Leap Strike \u{2014} During your turn, Shao Jun has flying and first strike.",
    )],
    abilities: &[ability(
        tap_untapped(2, untapped_artifact_you_control),
        effects::damage_each_opponent_n::<1>,
        "Rope Dart \u{2014} Tap two untapped artifacts you control: Shao Jun deals 1 damage to each opponent.",
    )],
    ..oracle::SHAO_JUN
};
