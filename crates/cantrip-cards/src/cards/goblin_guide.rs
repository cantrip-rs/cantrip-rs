use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Defending player reveals the top card of their library. If it's a land card, that player puts it into their hand."
/// (CR 508.5, 701.20a, 701.20b): the defending player is the one attacked, or the planeswalker's controller. A nonland card stays
/// on top, and an empty library reveals nothing.
fn defending_player_reveals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    let Some(&card) = top_of_library(g, defending, 1).first() else { return Ok(()) };
    g.reveal(defending, &[card]);
    g.end_sentence();
    if g.chars(card).is(CardType::Land) {
        g.return_to_hand_revealed(&[card]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        defending_player_reveals,
        "Whenever this creature attacks, defending player reveals the top card of their library. If it's a land card, that player puts it into their hand.",
    )],
    ..oracle::GOBLIN_GUIDE
};
