use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "This creature deals 1 damage to target creature. Tap that creature." The damage and the tap both need the target still
/// legal (CR 608.2b): with no legal target nothing happens.
fn damage_then_tap_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.damage(item.object, Target::Object(creature), 1);
    g.end_sentence();
    g.tap(creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP), damage_then_tap_that_creature, "{1}, {T}: This creature deals 1 damage to target creature. Tap that creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::STUN_SNIPER
};
