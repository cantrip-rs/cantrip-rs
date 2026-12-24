use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT;
use cantrip_oracle as oracle;

/// "That player skips their next combat phase" (CR 500.11, 614.10): the player dealt the damage. Each trigger is a skip of its own, so
/// a second one before the first is used up skips the combat phase after it as well (CR 614.10a).
fn that_player_skips_their_next_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        g.skip_next(item, player, SkippedPart::CombatPhase);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        that_player_skips_their_next_combat_phase,
        "Whenever this creature deals combat damage to a player, that player skips their next combat phase.",
    )],
    ..oracle::BLINDING_ANGEL
};
