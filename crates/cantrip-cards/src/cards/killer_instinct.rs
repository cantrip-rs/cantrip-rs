use cantrip_api::*;
use cantrip_mechanics::{delayed, haste_until_end_of_turn, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top card of your library. If it's a creature card, put it onto the battlefield. That creature gains haste until
/// end of turn. Sacrifice it at the beginning of the next end step." A card that isn't a creature card stays on top of the
/// library. The delayed ability is about the permanent this put there (CR 603.7c); none is made if the card did not reach the
/// battlefield.
fn reveal_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&top) = top_of_library(g, item.controller, 1).first() else { return Ok(()) };
    g.reveal(item.controller, &[top]);
    if !g.chars(top).is(CardType::Creature) {
        return Ok(());
    }
    let creature = g.put_onto_battlefield_by(top, item.controller, false, item.controller)?;
    if !g.is_on_battlefield(creature) {
        return Ok(());
    }
    haste_until_end_of_turn(g, item.object, creature);
    delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        reveal_the_top_card,
        "At the beginning of your upkeep, reveal the top card of your library. If it's a creature card, put it onto the battlefield. That creature gains haste until end of turn. Sacrifice it at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice it at the beginning of the next end step.")],
    ..oracle::KILLER_INSTINCT
};
