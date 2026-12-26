use cantrip_api::*;
use cantrip_mechanics::flashback;
use cantrip_oracle as oracle;

/// "Damage can't be prevented this turn." (CR 615.12): no damage can be prevented this turn, from the moment it resolves.
fn damage_cant_be_prevented(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    g.damage_cant_be_prevented();
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], damage_cant_be_prevented),
    ways: &[flashback::way(cost("{R}"), "Flashback {R}")],
    ..oracle::FLARING_PAIN
};
