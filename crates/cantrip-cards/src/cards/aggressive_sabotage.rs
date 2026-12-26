use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards. If this spell was kicked, it deals 3 damage to that player." The discard is the player's
/// choice (CR 701.9a); the damage is dealt to the same first target afterwards, and only if the kicker was paid (CR 120.3, 608.2c,
/// 702.33a). Nothing is dealt if that player is no longer a legal target as the spell resolves (CR 608.2b).
fn aggressive_sabotage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_discards::<2>(g, item)?;
    if item.kicked > 0 {
        effects::damage_first_target::<3>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{R}")),
    spell: spell(&[targets::PLAYER], aggressive_sabotage),
    ..oracle::AGGRESSIVE_SABOTAGE
};
