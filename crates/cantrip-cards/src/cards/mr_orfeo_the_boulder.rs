use cantrip_api::*;
use cantrip_mechanics::{double, targets, triggers};
use cantrip_oracle as oracle;

/// "Double target creature's power until end of turn." (CR 701.10a-c, shared in `double::power`): X is the power it has as
/// this resolves (the ruling).
fn double_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    double::power(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_ATTACK, double_its_power, "Whenever you attack, double target creature's power until end of turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::MR_ORFEO_THE_BOULDER
};
