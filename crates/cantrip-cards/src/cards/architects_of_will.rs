use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, look at the top three cards of target player's library, then put them back in any order" (CR 608.2c,
/// 401.4): the target player's library, looked at by the controller, reordered as the controller arranges it. With the target gone
/// nothing is looked at (CR 608.2b).
fn look_and_reorder(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    library::look_at_top_put_back_in_any_order(g, item.controller, player, item.object, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            look_and_reorder,
            "When this creature enters, look at the top three cards of target player's library, then put them back in any order.",
        )
        .targets(&[targets::PLAYER]),
        triggers::cycling(mana("{U/B}"), "Cycling {U/B} ({U/B}, Discard this card: Draw a card.)"),
    ],
    ..oracle::ARCHITECTS_OF_WILL
};
