use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever General Thunderbolt Ross and at least two other creatures attack, attacking creatures get +1/+0 until end of turn"
/// (CR 611.2c): every attacking creature, whoever controls it, as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        effects::attacking_creatures_get_until_end_of_turn::<1, 0>,
        "Whenever General Thunderbolt Ross and at least two other creatures attack, attacking creatures get +1/+0 until end of turn.",
    )],
    ..oracle::GENERAL_THUNDERBOLT_ROSS
};
