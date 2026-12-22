use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Morbid — When this creature enters, if a creature died this turn, put two +1/+1 counters on target creature." is an
/// intervening "if" (CR 603.4): any creature's death this turn counts (tokens too, CR 700.4), and it must have happened when
/// the creature enters and still be so as the ability resolves. The target is chosen as the ability goes on the stack
/// (CR 603.3d); with no death the ability never triggers and no target is asked for.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::two_plus_one_counters_on_target,
        "Morbid — When this creature enters, if a creature died this turn, put two +1/+1 counters on target creature.",
    )
    .targets(&[targets::CREATURE])
    .condition(history::a_creature_died_this_turn)],
    ..oracle::ULVENWALD_BEAR
};
