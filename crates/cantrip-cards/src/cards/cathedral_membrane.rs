use cantrip_api::*;
use cantrip_mechanics::{history, triggers};
use cantrip_oracle as oracle;

/// "It deals 6 damage to each creature it blocked this combat" (CR 120.3, 603.10a): asked of the history, so a creature that has since
/// been removed from combat counts, all at once, by this creature as it last existed (CR 113.7a).
fn six_damage_to_each_creature_it_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blocked = history::creatures_blocked_by_this_combat(g, item.object);
    let hits: Vec<_> = blocked.into_iter().map(|id| (item.object, Target::Object(id), 6)).collect();
    g.damage_together(&hits);
    Ok(())
}

/// Defender is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, triggers::this_dies_during_combat),
        six_damage_to_each_creature_it_blocked,
        "When this creature dies during combat, it deals 6 damage to each creature it blocked this combat.",
    )],
    ..oracle::CATHEDRAL_MEMBRANE
};
