use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{B}")),
    abilities: &[triggered(THIS_ENTERS, target_opponent_discards_a_card_per_kick, "When this creature enters, target opponent discards a card for each time it was kicked.")
        .targets(&[targets::OPPONENT])],
    ..oracle::BLOODHUSK_RITUALIST
};

/// "Target opponent discards a card for each time it was kicked" (CR 701.9a, 702.33d): the chosen opponent discards one card per
/// kick the source had as it entered, all of them together.
fn target_opponent_discards_a_card_per_kick(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let kicks = g.obj(item.object).kicked;
    if let Some(player) = targets::player(&*g, item, 0) {
        discard_chosen(g, player, item.object, kicks)?;
    }
    Ok(())
}
