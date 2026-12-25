use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "Exile all nonland permanents target player controls." (CR 115.1, 400.7): the permanents that player controls as it resolves,
/// exiled together (CR 608.2f, 101.4); a token among them ceases to exist (CR 111.7). Lands stay. With no legal target, nothing happens.
fn exile_their_nonland_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let nonlands: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    let exiled = g.exile_all(&nonlands);
    delayed::at_next_end_step_about(g, item, 0, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], exile_their_nonland_permanents),
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return the exiled cards to the battlefield under their owner's control at the beginning of the next end step.")],
    ..oracle::SUDDEN_DISAPPEARANCE
};
