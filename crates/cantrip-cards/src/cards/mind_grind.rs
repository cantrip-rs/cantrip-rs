use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Each opponent reveals cards from the top of their library until they reveal X land cards, then puts all cards revealed this
/// way into their graveyard. X can't be 0." (CR 701.20a, 107.3a): every opponent reveals, and the cards of all of them go to
/// their graveyards together. An opponent with fewer than X lands in their library reveals the whole of it.
fn each_opponent_reveals_until_x_lands_then_puts_them_into_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let mut revealed: Vec<ObjectId> = Vec::new();
    for player in opponents {
        let (found, rest) = library::reveal_until_n(g, player, item.x as usize, &|q, card| q.chars(card).is(CardType::Land));
        revealed.extend(rest);
        revealed.extend(found);
    }
    g.put_into_graveyard(&revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    x_cant_be_zero: true,
    spell: spell(&[], each_opponent_reveals_until_x_lands_then_puts_them_into_graveyard),
    ..oracle::MIND_GRIND
};
