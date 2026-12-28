use cantrip_api::*;
use cantrip_mechanics::{discard_two_unless_discarding, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards unless they discard an artifact card" (CR 608.2d, 118.12): the target chooses between discarding
/// an artifact card and discarding two cards of any kind (the choice is made as the spell resolves).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    discard_two_unless_discarding(g, item, &[player], |chars| chars.is(CardType::Artifact))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    labels: &["Discard an artifact card", "Discard two cards"],
    ..oracle::WRENCH_MIND
};
