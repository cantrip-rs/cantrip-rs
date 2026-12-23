use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, pump, triggers};
use cantrip_oracle as oracle;

/// Count the lands the defending player controls as the ability resolves (CR 608.2h). The attacked player is
/// the defending player, so this card's controller's lands are not counted.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    let count = lands_you_control(g, defending) as i32;
    pump(g, item.object, item.object, count, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow,
        "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of lands defending player controls.",
    )],
    ..oracle::TERRA_RAVAGER
};
