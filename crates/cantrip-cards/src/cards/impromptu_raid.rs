use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top card of your library. If it isn't a creature card, put it into your graveyard. Otherwise, put that card onto
/// the battlefield. That creature gains haste. Sacrifice it at the beginning of the next end step." The haste has no duration
/// (the card's ruling: a creature that isn't sacrificed keeps it). The delayed ability is about the permanent this put there
/// (CR 603.7c); none is made if the card did not reach the battlefield.
fn reveal_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&top) = top_of_library(g, item.controller, 1).first() else { return Ok(()) };
    g.reveal(item.controller, &[top]);
    if !g.chars(top).is(CardType::Creature) {
        g.put_into_graveyard(&[top]);
        return Ok(());
    }
    let creature = g.put_onto_battlefield_by(top, item.controller, false, item.controller)?;
    if !g.is_on_battlefield(creature) {
        return Ok(());
    }
    effects::gain_haste(g, item.object, creature);
    delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R/G}"),
        reveal_the_top_card,
        "{2}{R/G}: Reveal the top card of your library. If it isn't a creature card, put it into your graveyard. Otherwise, put that card onto the battlefield. That creature gains haste. Sacrifice it at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice it at the beginning of the next end step.")],
    ..oracle::IMPROMPTU_RAID
};
