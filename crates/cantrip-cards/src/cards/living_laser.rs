use cantrip_api::*;
use cantrip_mechanics::{delayed, history, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever Living Laser attacks, for each card you've discarded this turn, create a token that's a copy of Living Laser, except
/// the token isn't legendary. The tokens enter tapped and attacking. Exile the tokens at the beginning of the next end step"
/// (CR 508.4, 707.2, 707.9b, 603.7): the cards you discarded this turn are counted as the ability resolves (CR 608.2h; the
/// discards of the opponents do not count). The tokens were never declared as attackers, so "whenever attacks" does not
/// trigger for them (CR 508.4), and their controller chooses what they attack (CR 508.4). The copy is of Living Laser's
/// copiable values as it is, the exception made; the copy of the token is not "an attacking creature" for this ability.
fn copy_for_each_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let count = history::cards_discarded_this_turn(g, you);
    if count == 0 {
        return Ok(());
    }
    let values = g.copiable_values(item.object).nonlegendary();
    let tokens = g.create_token_copies_attacking(values, you, count, true, None)?;
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        copy_for_each_discard,
        "Whenever Living Laser attacks, for each card you've discarded this turn, create a token that's a copy of Living Laser, except the token isn't legendary. The tokens enter tapped and attacking. Exile the tokens at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile the tokens at the beginning of the next end step.")],
    ..oracle::LIVING_LASER
};
