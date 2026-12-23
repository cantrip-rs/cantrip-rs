use cantrip_api::*;
use cantrip_mechanics::{damage_target, exile_and_return_target_0, greatest_power, targets};
use cantrip_oracle as oracle;

/// "Go Ninja Go deals damage equal to the greatest power among creatures you control to target creature an opponent controls": the
/// power is read as this mode is performed (CR 608.2h), after the first mode if both were chosen, so a creature that came back
/// from it counts as it is now; none (or none above 0) deals no damage (CR 120.8).
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = greatest_power::among_creatures_you_control(g, item.controller);
    // A negative greatest power deals no damage (CR 107.1b).
    damage_target(g, item, 0, u32::try_from(greatest).unwrap_or(0));
    Ok(())
}

/// "Choose one or both" (CR 700.2): the modes are carried out in the order printed (CR 700.2a).
static MODAL: ModalDef = modes(&[
    mode(exile_and_return_target_0, "Exile target creature you control, then return it to the battlefield under its owner's control.")
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    mode(damage, "Go Ninja Go deals damage equal to the greatest power among creatures you control to target creature an opponent controls.")
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::GO_NINJA_GO };
