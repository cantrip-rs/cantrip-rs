use cantrip_api::*;
use cantrip_mechanics::{choose, players};
use cantrip_oracle as oracle;

/// "Starting with you, each player separates all permanents they control into three piles. Then each player chooses one of their
/// piles at random and sacrifices those permanents." (CR 700.3, 101.4): each player sees the piles made before theirs. No pile is
/// picked until every player has separated, a pile may be empty and be picked, and all the sacrifices are at once.
fn sacrifice_a_random_pile_of_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    let mut piles: Vec<(PlayerId, [Vec<ObjectId>; 3])> = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let all = g.permanents_of(player);
        let (first, rest) = choose::separate(g, Some(player), item.object, all)?;
        let (second, third) = choose::separate(g, Some(player), item.object, rest)?;
        piles.push((player, [first, second, third]));
        Ok(())
    })?;
    g.end_sentence();
    let mut sacrifices: Vec<(PlayerId, ObjectId)> = Vec::new();
    for (player, piles) in &piles {
        let picked = g.choose_at_random(piles.len());
        sacrifices.extend(piles[picked].iter().map(|&id| (*player, id)));
    }
    g.sacrifice_each(&sacrifices);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], sacrifice_a_random_pile_of_three), ..oracle::WHIMS_OF_THE_FATES };
