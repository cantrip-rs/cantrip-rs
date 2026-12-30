use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Target player mills X cards, where X is the number of charge counters on this artifact." X is read as the
/// ability resolves, from this artifact as it last was if it has left the battlefield (CR 608.2h).
fn mill_as_many_as_charge_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = g.obj(item.object).counters(CounterKind::Charge).max(0) as u32;
    g.mill(player, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>, "{T}: Put a charge counter on this artifact."),
        ability(TAP, mill_as_many_as_charge_counters, "{T}: Target player mills X cards, where X is the number of charge counters on this artifact.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::GRINDCLOCK
};
