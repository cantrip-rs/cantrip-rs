use cantrip_api::*;
use cantrip_mechanics::{effects, history, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Morbid — At the beginning of each end step, if a creature died this turn, destroy target non-Demon creature." (CR 207.2c,
/// 603.4, 701.8a): not optional, so its controller's own creature is chosen when it is the only one (the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::destroy_first_target,
        "Morbid \u{2014} At the beginning of each end step, if a creature died this turn, destroy target non-Demon creature.",
    )
    .condition(history::a_creature_died_this_turn)
    .targets(&[target(targets::creature_not_of_subtype::<{ lands::sub(Subtype::Demon) }>)])],
    ..oracle::REAPER_FROM_THE_ABYSS
};
