use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature enters with a shield counter on it" (CR 614.1c, 122.1c).
/// "Whenever this creature attacks, target creature you control has base power and toughness 4/4 until end of turn" (CR 613.4b,
/// 611.2a): the ability's first target, set in layer 7b.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::Shield as usize }>),
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::set_first_target_base_pt::<4, 4>,
        "Whenever this creature attacks, target creature you control has base power and toughness 4/4 until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::VOICE_OF_THE_VERMIN
};
