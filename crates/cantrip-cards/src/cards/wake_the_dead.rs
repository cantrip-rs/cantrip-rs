use cantrip_api::*;
use cantrip_mechanics::{combat, delayed, targets};
use cantrip_oracle as oracle;

/// "During combat on an opponent's turn" (CR 506.1, 601.3).
fn during_combat_on_an_opponents_turn(q: &dyn Query, asker: &Asker) -> bool {
    combat::during_combat(q) && q.state().opponents(asker.controller).any(|p| p == q.state().turn.active)
}

/// "Return X target creature cards from your graveyard to the battlefield. Sacrifice those creatures at the beginning of the next
/// end step." (CR 603.7c): they enter together, and one delayed ability is about exactly the ones that did.
fn wake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = targets::legal_objects(g, item).into_iter().map(|card| (card, item.controller)).collect();
    let returned = g.put_all_onto_battlefield(&cards)?;
    g.end_sentence();
    if !returned.is_empty() {
        delayed::at_next_end_step_about(g, item, 0, &returned);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cast_only_if: Some(during_combat_on_an_opponents_turn),
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.counted()], wake),
    delayed: &[delayed_trigger(delayed::sacrifice_created, "Sacrifice those creatures at the beginning of the next end step.")],
    ..oracle::WAKE_THE_DEAD
};
