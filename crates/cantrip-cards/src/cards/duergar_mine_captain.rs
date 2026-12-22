use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Attacking creatures get +1/+0 until end of turn." (CR 611.2c): the creatures attacking as it resolves (the ruling),
/// whoever controls them.
fn pump_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::attacking_creatures_get(g, item.object, 1, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{R/W}, {Q}"), pump_attackers, "{1}{R/W}, {Q}: Attacking creatures get +1/+0 until end of turn.")],
    ..oracle::DUERGAR_MINE_CAPTAIN
};
