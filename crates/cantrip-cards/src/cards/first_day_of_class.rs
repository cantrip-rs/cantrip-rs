use cantrip_api::*;
use cantrip_mechanics::{delayed, learn, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control enters this turn, ..." (CR 603.7b): this spell's one delayed ability for the rest of the
/// turn, set up as it resolves. "Learn." (CR 701.48a) follows as its own sentence.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    g.end_sentence();
    learn::learn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    delayed: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        delayed::counter_and_haste_on_entered,
        "Whenever a creature you control enters this turn, put a +1/+1 counter on it and it gains haste until end of turn.",
    )],
    ..oracle::FIRST_DAY_OF_CLASS
};
