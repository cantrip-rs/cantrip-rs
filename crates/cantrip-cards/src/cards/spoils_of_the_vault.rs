use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Choose a card name. Reveal cards from the top of your library until you reveal a card with that name, then put that card into
/// your hand. Exile all other cards revealed this way, and you lose 1 life for each of the exiled cards." (CR 201.3, 701.20a,
/// 119.3): the name need not be one in the library (the ruling), which is then revealed and exiled whole.
fn spoils(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let ask = RequestKind::ChooseName { source: item.object, looked_at: Vec::new(), suggestion: None, kind: NameKind::ANY };
    let Answer::Name(Some(wanted)) = g.ask(you, ask)? else { return Ok(()) };
    let exiled = library::reveal_until_to_hand_rest_exiled(g, you, &|q, card| library::card_has_name(q, q.chars(card).card, wanted));
    g.lose_life(you, exiled.len() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], spoils), ..oracle::SPOILS_OF_THE_VAULT };
