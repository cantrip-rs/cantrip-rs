use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "Return that card to the battlefield under your control at the beginning of the next end step" (CR 603.7c): a delayed
/// ability about the cards the creature became in the graveyard, set up as the dies ability resolves.
fn return_it_at_the_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        // Made whatever the creature became: a token has ceased to exist by then (CR 111.7), and the ability finds nothing.
        let cards = g.found_all_after_move(creature);
        delayed::at_next_end_step_about(g, item, 0, &cards);
    }
    Ok(())
}

/// "Whenever Avacyn or another nontoken creature you control dies" (CR 700.4, 603.10a): a dies ability, looked back on, so it also
/// fires for a creature that died in the same event as this one, and once for each of them; Avacyn herself triggers it whatever she
/// is, a token copy of her included, though a token that dies leaves nothing to return (CR 111.7). "That card" is every card a
/// merged permanent was, which dies once (CR 731.3, 731.3c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_OR_ANOTHER_NONTOKEN_CREATURE_YOU_CONTROL_DIES,
        return_it_at_the_next_end_step,
        "Whenever Avacyn or another nontoken creature you control dies, return that card to the battlefield under your control at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(
        delayed::return_carried_under_your_control,
        "Return that card to the battlefield under your control at the beginning of the next end step.",
    )],
    ..oracle::AVACYN_ANGEL_OF_HORROR
};
