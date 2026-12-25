use cantrip_api::*;
use cantrip_mechanics::{hand, select, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When Vendilion Clique enters, look at target player's hand. You may choose a nonland card from it. If you do, that player
/// reveals the chosen card, puts it on the bottom of their library, then draws a card." (CR 701.20a, 701.20e, 608.2d, 401.4): only
/// the ability's controller sees the hand; the card chosen is revealed to all as it moves, and the draw comes after it, only when
/// a card was chosen. The player may be the ability's controller. Nothing happens if they are no longer a legal target (CR 608.2b).
fn look_and_tuck(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let Some(card) = hand::look_and_may_choose(g, item, player, Purpose::PutOnBottom, select::NONLAND_CARD)? else { return Ok(()) };
    g.begin_effect_reveal(player, &[card]);
    let put = g.move_together_revealed(&[(card, Zone::library(player))], MoveReason::Other);
    g.arrange_library(player, &[], &put);
    g.end_effect_reveal(&[card]);
    g.draw(player, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_and_tuck,
        "When Vendilion Clique enters, look at target player's hand. You may choose a nonland card from it. If you do, that player reveals the chosen card, puts it on the bottom of their library, then draws a card.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::VENDILION_CLIQUE
};
