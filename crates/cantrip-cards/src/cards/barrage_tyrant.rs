use cantrip_api::*;
use cantrip_mechanics::{damage_target, devoid, targets};
use cantrip_oracle as oracle;

/// "Another colorless creature" (CR 105.2c): a creature other than this one, colorless as the layers have it now, under the
/// controller's control (the sacrifice cost only takes the controller's own permanents).
fn another_colorless_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && q.chars(id).is(CardType::Creature) && q.chars(id).colors.is_empty()
}

/// "This creature deals damage equal to the sacrificed creature's power to any target" (CR 701.21, 608.2h): the power of the creature
/// the cost sacrificed, as it last existed on the battlefield; a power of 0 or less deals no damage (CR 120.8).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = g.cost_objects(item).first().map_or(0, |&creature| targets::power_or_last_known(g, creature));
    if power > 0 {
        damage_target(g, item, 0, power as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{2}{R}").and(Cost::sacrifice(1, another_colorless_creature)),
        effect,
        "{2}{R}, Sacrifice another colorless creature: This creature deals damage equal to the sacrificed creature's power to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::BARRAGE_TYRANT
};
