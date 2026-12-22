use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets};
use cantrip_oracle as oracle;

/// "Target player draws three cards." Its only way to be cast is suspend 4 (CR 702.62a), for {U}; it has no mana cost, so the
/// free cast at the last upkeep is its only cast.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws(g, item, 0, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    abilities: &[suspend::ability(mana("{U}"), "Suspend 4\u{2014}{U}")],
    suspend: Some(SuspendDef { count: 4, cost: mana("{U}") }),
    ..oracle::ANCESTRAL_VISION
};
