use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Switch this creature's power and toughness until end of turn." (CR 613.4d, layer 7d).
fn switch_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::switch_power_toughness_this_turn(g, item.object, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}"), switch_this, "{3}: Switch this creature's power and toughness until end of turn.")],
    ..oracle::MYR_QUADROPOD
};
