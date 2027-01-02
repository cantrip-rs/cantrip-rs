use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "Brion Stoutarm deals damage equal to the sacrificed creature's power to target player or planeswalker" (CR 701.21, 608.2h): the
/// power the creature this cost sacrificed had as it last existed on the battlefield; a power of 0 or less deals no damage (CR 120.8).
fn damage_equal_to_sacrificed_creatures_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = g.cost_objects(item).first().map_or(0, |&creature| targets::power_or_last_known(g, creature));
    damage_target(g, item, 0, power.max(0) as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(TAP).and(sacrifice(1, targets::filters::another_creature)),
        damage_equal_to_sacrificed_creatures_power,
        "{R}, {T}, Sacrifice another creature: Brion Stoutarm deals damage equal to the sacrificed creature's power to target player or planeswalker.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::BRION_STOUTARM
};
