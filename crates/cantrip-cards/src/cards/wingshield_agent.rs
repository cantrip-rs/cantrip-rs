use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature enters with a shield counter on it" (CR 614.1c, 122.1c).
/// "Whenever this creature attacks, up to one other target creature gains flying until end of turn" (CR 508.1m, 603.3d,
/// 611.2a): with no target chosen nothing is granted.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_a_counter::<{ CounterKind::Shield as usize }>),
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::first_target_gains_flying,
        "Whenever this creature attacks, up to one other target creature gains flying until end of turn.",
    )
    .targets(&[up_to_one(targets::OTHER_CREATURE.filter)])],
    ..oracle::WINGSHIELD_AGENT
};
