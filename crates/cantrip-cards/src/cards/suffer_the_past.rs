use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Exile X target cards from target player's graveyard. For each card exiled this way, that player loses 1 life and you
/// gain 1 life." (CR 107.3a, 406.2, 119.3): the cards still legal are exiled at once, and the life is as many as were really
/// exiled, one loss and one gain (the rulings). A player who is no longer a legal target loses nothing, the cards are still
/// exiled and the life still gained.
fn suffer(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g.state().spec_targets(item, 1).filter_map(|slot| targets::object(g, item, slot)).collect();
    let exiled = g.exile_all(&cards).len() as i32;
    g.end_sentence();
    if let Some(player) = targets::player(g, item, 0) {
        g.lose_life(player, exiled);
    }
    g.gain_life(item.controller, exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER, target(targets::card_in_their_graveyard).counted()], suffer),
    ..oracle::SUFFER_THE_PAST
};
