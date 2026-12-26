use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player takes an extra turn after this one. Return up to one target nonland permanent to its owner's hand. Exile Karn's Temporal
/// Sundering" (CR 500.7, 608.2b-c): one illegal target leaves the other instruction and the exile as they are.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_takes_extra_turns::<1>(g, item)?;
    if let Some(permanent) = targets::object(g, item, 1) {
        g.return_to_hand(&[permanent]);
    }
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER, targets::NONLAND_PERMANENT.optional()], effect),
    ..oracle::KARNS_TEMPORAL_SUNDERING
};
