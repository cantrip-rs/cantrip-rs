use cantrip_api::*;
use cantrip_mechanics::{affinity, targets};
use cantrip_oracle as oracle;

/// "Rebel Salvo deals 5 damage to target creature or planeswalker. That permanent loses indestructible until end of turn." The
/// damage is dealt first; the loss of indestructible is a continuous effect from this spell (CR 611.2a), so a creature it
/// has just dealt lethal damage to is destroyed by state-based actions after the spell resolves (CR 704.5g, 702.12b). Nothing
/// of the loss happens if the target is no longer legal as the spell resolves (CR 608.2b).
fn rebel_salvo(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.damage(item.object, Target::Object(permanent), 5);
    g.add_effect(item.object, permanent, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_equipment],
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], rebel_salvo),
    ..oracle::REBEL_SALVO
};
