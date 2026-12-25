use cantrip_api::*;
use cantrip_mechanics::{devotion::devotion, hand, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target player reveals a number of cards from their hand equal to your devotion to black. You choose
/// one of them. That player discards that card." (CR 701.20a, 701.9a, 700.5, 612.2): the devotion is counted once, as the ability
/// resolves, to the color its "black" was as it was put on the stack (CR 113.7a). Nothing happens if the player is no longer a
/// legal target (CR 608.2b).
fn reveal_and_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let count = devotion(&*g, item.controller, g.words(item.object).color(Color::Black));
    hand::reveals_some_you_choose_one_to_discard(g, item, player, count)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_and_discard,
        "When this creature enters, target player reveals a number of cards from their hand equal to your devotion to black. You choose one of them. That player discards that card.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::DISCIPLE_OF_PHENAX
};
