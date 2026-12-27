use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scouring Sands deals 1 damage to each creature your opponents control. Scry 1." (CR 120.3, 701.22). It has no target,
/// so the scry always happens.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_opponents_control(g, item, 1);
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SCOURING_SANDS };
