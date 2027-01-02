use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. Sacrifice that creature at the beginning of the next end
/// step." (CR 603.7a): the creature enters under your control, and the sacrifice is a delayed trigger about that object only
/// (CR 603.7c).
fn return_then_sacrifice_at_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    if g.is_on_battlefield(creature) {
        delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_then_sacrifice_at_next_end_step),
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice that creature at the beginning of the next end step.")],
    ..oracle::FOOTSTEPS_OF_THE_GORYO
};
