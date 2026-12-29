use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, effects};
use cantrip_oracle as oracle;

/// "Skull Rend deals 2 damage to each opponent. Those players each discard two cards at random" (CR 120.3, 701.9b): two cards of each
/// opponent's hand are picked at random, a smaller hand going whole, and all of them are discarded together. The damage need not have
/// been dealt (the 2012-10-01 ruling).
fn damage_each_opponent_then_each_discards_two_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_n::<2>(g, item)?;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut discarded = Vec::new();
    for player in opponents {
        discarded.extend(cards_at_random_from_hand(g, player, 2));
    }
    g.discard_at_random(&discarded, false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], damage_each_opponent_then_each_discards_two_at_random),
    ..oracle::SKULL_REND
};
