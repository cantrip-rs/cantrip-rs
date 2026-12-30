use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{3}, {T}: Target player mills X cards, where X is the number of oil counters on this artifact." X is read as the
/// ability resolves, from this artifact as it last was if it has left the battlefield (CR 608.2h).
fn mill_as_many_as_oil_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = g.obj(item.object).counters(CounterKind::Oil).max(0) as u32;
    g.mill(player, x);
    Ok(())
}

/// "This artifact enters with two oil counters on it." (CR 122.6, 614.1c)
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Oil as usize }, 2>),
    abilities: &[ability(
        cost("{3}").and(TAP),
        mill_as_many_as_oil_counters,
        "{3}, {T}: Target player mills X cards, where X is the number of oil counters on this artifact.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::FONT_OF_PROGRESS
};
