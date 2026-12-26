use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player skips their next combat phase this turn" (CR 614.10): one that is still to come in this turn. The skip ends with the turn, so
/// it does nothing to a player whose turn it isn't, or whose last combat phase of the turn has begun (the 2004-10-04 rulings).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.skip_next_for(item, player, SkippedPart::CombatPhase, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::MOMENT_OF_SILENCE
};
