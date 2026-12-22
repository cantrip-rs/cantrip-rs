use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target player reveals a card at random from their hand, then loses life equal to that card's mana value." (CR 701.9b, 701.20a,
/// 202.3): the card stays in the hand. With no card in hand nothing is revealed and no life is lost.
fn reveal_at_random_then_lose_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let shown = cards_at_random_from_hand(g, player, 1);
    let Some(&card) = shown.first() else { return Ok(()) };
    g.reveal(player, &shown);
    g.lose_life(player, g.mana_value(card) as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_at_random_then_lose_its_mana_value,
        "When this creature enters, target player reveals a card at random from their hand, then loses life equal to that card's mana value.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::SINGE_MIND_OGRE
};
