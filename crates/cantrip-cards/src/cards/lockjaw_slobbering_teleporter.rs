use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "When you do, Lockjaw and up to one other target creature you control can't be blocked this turn" (CR 509.1b, 611.2c): Lockjaw
/// itself and the first target, if it is still a legal target as the reflexive ability resolves (CR 608.2b). Both are effects
/// rather than abilities they gain (CR 113.1a), so they end when the turn ends.
fn lockjaw_and_up_to_one_other_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::this_cant_be_blocked_this_turn(g, item)?;
        effects::target_creature_cant_be_blocked_this_turn(g, item)
    })
}

/// "Put a +1/+1 counter on Lockjaw. When you do, ..." (CR 603.12): the reflexive ability triggers only if the counter was put on, so
/// not for a Lockjaw that has left the battlefield (CR 400.7). Auron, Venerated Guardian does the same.
fn counter_then_reflexive_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.obj(item.object).counters(CounterKind::PlusOne);
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    if g.obj(item.object).counters(CounterKind::PlusOne) > before {
        let card = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(card, 0), Target::Object(item.object));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        counter_then_reflexive_cant_be_blocked,
        "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, put a +1/+1 counter on Lockjaw. When you do, Lockjaw and up to one other target creature you control can't be blocked this turn.",
    )
    .condition(history::you_cast_a_noncreature_spell_this_turn)],
    delayed: &[delayed_trigger(
        lockjaw_and_up_to_one_other_cant_be_blocked,
        "When you do, Lockjaw and up to one other target creature you control can't be blocked this turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL.optional()])],
    ..oracle::LOCKJAW_SLOBBERING_TELEPORTER
};
