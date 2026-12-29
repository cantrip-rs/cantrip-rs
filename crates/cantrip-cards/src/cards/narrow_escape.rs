use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Return target permanent you control to its owner's hand. You gain 4 life." (CR 400.3, 119.3, 608.2b): nothing happens, not
/// even the life, if the permanent is no longer a legal target.
fn return_target_permanent_you_control_and_gain_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.return_to_hand(&[permanent]);
    g.gain_life(item.controller, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_YOU_CONTROL], return_target_permanent_you_control_and_gain_four),
    ..oracle::NARROW_ESCAPE
};
