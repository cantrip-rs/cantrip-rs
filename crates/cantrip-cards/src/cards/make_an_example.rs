use cantrip_api::*;
use cantrip_mechanics::{choose, players};
use cantrip_oracle as oracle;

/// "Each opponent separates the creatures they control into two piles. For each opponent, you choose one of their piles. Each opponent
/// sacrifices the creatures in their chosen pile. (Piles can be empty.)" (CR 700.3, 101.4, 608.2c-d): the opponents separate in turn
/// order, each knowing the piles made before; then you choose a pile of each; then all of them sacrifice at once.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != you).collect();
    let mut piles: Vec<(PlayerId, Vec<ObjectId>, Vec<ObjectId>)> = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        let creatures = choose::creatures_of(g, opponent);
        let (first, second) = choose::separate(g, Some(opponent), item.object, creatures)?;
        piles.push((opponent, first, second));
        Ok(())
    })?;
    let mut sacrificed: Vec<(PlayerId, ObjectId)> = Vec::new();
    for (opponent, first, second) in piles {
        if first.is_empty() && second.is_empty() {
            continue;
        }
        let (chosen, _) = choose::pile(g, you, item.object, first, second)?;
        sacrificed.extend(chosen.into_iter().map(|creature| (opponent, creature)));
    }
    g.sacrifice_each(&sacrificed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::MAKE_AN_EXAMPLE };
