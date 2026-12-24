use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Switch its power and toughness until end of turn" (CR 611.2a, 613.4d): in layer 7d, after every other change to them, one made
/// later this turn included.
fn switch_power_and_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::switch_power_toughness_this_turn(g, item.object, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        switch_power_and_toughness,
        "Whenever this creature attacks, switch its power and toughness until end of turn.",
    )],
    ..oracle::VALAKUT_FIREBOAR
};
