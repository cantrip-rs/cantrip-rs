use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Morbid — When this creature enters, if a creature died this turn, target creature gets -4/-4 until end of turn." (CR 603.4,
/// 700.4, 611.2a): the target is chosen as the ability goes on the stack (CR 603.3d); with no death no ability and no target.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_creature_gets::<-4, -4>,
        "Morbid — When this creature enters, if a creature died this turn, target creature gets -4/-4 until end of turn.",
    )
    .targets(&[targets::CREATURE])
    .condition(history::a_creature_died_this_turn)],
    ..oracle::MORKRUT_BANSHEE
};
