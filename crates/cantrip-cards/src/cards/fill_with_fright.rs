use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards. Scry 2." The target player chooses which two cards to discard (CR 701.9a), and the
/// scry is done by the spell's controller after the discard (CR 608.2c); the scry happens only while the spell still has a
/// legal target (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.target(0).player() else { return Ok(()) };
    discard_chosen(g, player, item.object, 2)?;
    effects::scry_two(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::FILL_WITH_FRIGHT
};
