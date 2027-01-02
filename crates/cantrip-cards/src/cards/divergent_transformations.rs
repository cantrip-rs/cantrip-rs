use cantrip_api::*;
use cantrip_mechanics::{library, targets, undaunted::undaunted};
use cantrip_oracle as oracle;

/// "Exile two target creatures. For each of those creatures, its controller reveals cards from the top of their library until
/// they reveal a creature card, puts that card onto the battlefield, then shuffles the rest into their library." (CR 608.2b,
/// 608.2c, 701.20a, 701.24a): a target no longer legal is neither exiled nor replaced. Then one at a time, the players in turn
/// order from the active player, a player who controlled both doing it twice (the rulings).
fn exile_and_replace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    let controllers: Vec<PlayerId> = creatures.iter().map(|&creature| g.controller(creature)).collect();
    g.exile_all(&creatures);
    let players: Vec<PlayerId> = g.state().apnap().collect();
    for player in players {
        for _ in controllers.iter().filter(|&&controller| controller == player) {
            g.end_sentence();
            let (found, _) = library::reveal_until(g, player, &|q, card| q.chars(card).is(CardType::Creature));
            if let Some(card) = found {
                g.put_onto_battlefield(card, player, false)?;
            }
            g.end_sentence();
            g.shuffle(player);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2)], exile_and_replace),
    own_cost_changes: &[undaunted],
    ..oracle::DIVERGENT_TRANSFORMATIONS
};
