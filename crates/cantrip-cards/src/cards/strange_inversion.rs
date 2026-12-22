use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Switch target creature's power and toughness until end of turn" (CR 613.4d, 611.2a).
fn switch_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::switch_power_toughness_this_turn(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], switch_target_creature),
    splice: Some(Splice::onto_arcane(cost("{1}{R}"))),
    ..oracle::STRANGE_INVERSION
};
