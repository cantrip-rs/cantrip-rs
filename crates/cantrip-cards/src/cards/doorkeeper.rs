use cantrip_api::*;
use cantrip_mechanics::{creatures_with_defender_you_control, targets};
use cantrip_oracle as oracle;

/// "{2}{U}, {T}: Target player mills X cards, where X is the number of creatures you control with defender." X is counted
/// as the ability resolves (CR 608.2h).
fn mill_as_many_as_defenders_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = creatures_with_defender_you_control(g, item.controller) as u32;
    g.mill(player, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{U}").and(TAP), mill_as_many_as_defenders_you_control, "{2}{U}, {T}: Target player mills X cards, where X is the number of creatures you control with defender.")
        .targets(&[targets::PLAYER])],
    ..oracle::DOORKEEPER
};
