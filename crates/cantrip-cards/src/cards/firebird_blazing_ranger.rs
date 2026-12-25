use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Other attacking creatures get +X/+0 until end of turn, where X is Firebird's power" (CR 611.2c): X is Firebird's power as the
/// ability resolves, or its last power on the battlefield if it has left (CR 608.2h, 113.7a); a negative power counts as 0
/// (CR 107.1b).
fn other_attackers_get_plus_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    let x = targets::power_or_last_known(g, source).max(0);
    effects::pump_creatures_where(g, source, |g, id| id != source && g.is_attacking(id), x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        other_attackers_get_plus_its_power,
        "Whenever Firebird attacks, other attacking creatures get +X/+0 until end of turn, where X is Firebird's power.",
    )],
    ..oracle::FIREBIRD_BLAZING_RANGER
};
