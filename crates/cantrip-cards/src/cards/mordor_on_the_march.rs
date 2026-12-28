use cantrip_api::*;
use cantrip_mechanics::{choose, copy, delayed, library, select, storm};
use cantrip_oracle as oracle;

/// "Exile a creature card from your graveyard. Create a token that's a copy of it. It gains haste until end of turn. Exile it at the
/// beginning of the next end step." (CR 701.13a, 707.2, 613.1f, 603.7c): the card is chosen as this resolves, not targeted (CR 608.2d),
/// and must be if there is one. The token has the card's copiable values, and haste is no part of them (the rulings). If the card did
/// not reach exile there is no token.
fn exile_and_copy_a_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard = g.graveyard_of(you);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, graveyard, select::creature_cards(select::as_many_as_can(1)))?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    let values = g.copiable_values(card);
    let exiled = g.exile(card);
    g.end_sentence();
    if !library::is_still_exiled(g, exiled) {
        return Ok(());
    }
    let tokens = copy::create_token_copy_with_haste(g, item, values, Duration::EndOfTurn)?;
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_and_copy_a_creature_card),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::MORDOR_ON_THE_MARCH
};
