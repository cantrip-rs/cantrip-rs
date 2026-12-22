use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Target player reveals their hand and the top card of their library. You choose a card revealed this way. That player puts the
/// chosen card on the bottom of their library." (CR 701.20a, 608.2d, 401.4): one choice among everything revealed, by the spell's
/// controller. The chosen card is still revealed as it moves (CR 701.20a, 603.10a).
fn put_a_revealed_card_on_the_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let mut revealed = g.hand_of(player).to_vec();
    revealed.extend(top_of_library(g, player, 1));
    g.begin_effect_reveal(player, &revealed);
    let chosen = choose::select(g, item.controller, item.object, Purpose::PutOnBottom, revealed.clone(), select::cards(select::exactly(1)))?;
    let moves: Vec<(ObjectId, Zone)> = chosen.iter().map(|&card| (card, Zone::library(player))).collect();
    let put = g.move_together_revealed(&moves, MoveReason::Other);
    g.arrange_library(player, &[], &put);
    g.end_effect_reveal(&revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], put_a_revealed_card_on_the_bottom),
    madness: Some(mana("{1}{B}")),
    ..oracle::PSYCHOTIC_EPISODE
};
