use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_mechanics::triggers::EACH_END_STEP;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_END_STEP,
        effects::damage_each_opponent_n::<2>,
        "At the beginning of each end step, if you put a counter on a creature this turn, this enchantment deals 2 damage to each opponent.",
    )
    .condition(history::you_put_a_counter_on_a_creature_this_turn)],
    ..oracle::LASTING_TARFIRE
};
