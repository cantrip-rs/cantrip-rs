use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Exile target creature an opponent controls with mana value 2 or less and all other creatures that player controls with the
/// same name as that creature. Then that player reveals their hand and exiles all cards with that name from their hand and
/// graveyard." (CR 201.2a, 608.2b, 608.2h). The player and the name are read before the creature leaves; a face-down creature
/// has no name, so nothing shares it (the ruling). The creatures go together, then the cards.
fn legions_end(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(target);
    let names = library::object_names(g, target);
    let shares = |g: &dyn Game, id: ObjectId| library::object_names(g, id).iter().any(|name| names.contains(name));
    let mut creatures = vec![target];
    creatures.extend(
        g.state()
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| id != target && g.controller(id) == player && g.chars(id).is(CardType::Creature) && shares(g, id)),
    );
    g.exile_all(&creatures);
    g.end_sentence();
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    if !hand.is_empty() {
        g.reveal(player, &hand);
    }
    let cards: Vec<ObjectId> = hand.into_iter().chain(g.state().graveyard_cards(player)).filter(|&id| shares(g, id)).collect();
    g.exile_all(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_an_opponent_controls_with_mana_value_at_most::<2>)], legions_end),
    ..oracle::LEGIONS_END
};
