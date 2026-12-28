use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Investigate" (CR 701.16a): one Clue for its controller.
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        investigate,
        "At the beginning of each end step, if you put a counter on a creature this turn, investigate.",
    )
    .condition(history::you_put_a_counter_on_a_creature_this_turn)],
    ..oracle::LORD_JYSCAL_GUADO
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
