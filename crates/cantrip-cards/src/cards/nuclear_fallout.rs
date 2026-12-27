use cantrip_api::*;
use cantrip_mechanics::effects::pump_all_creatures;
use cantrip_mechanics::rad;
use cantrip_oracle as oracle;

/// "Each creature gets twice -X/-X until end of turn. Each player gets X rad counters." Twice -X/-X is one effect of
/// -2X/-2X on the creatures on the battlefield as it resolves (CR 611.2c). The counters are given while creatures with
/// toughness 0 or less are still there: state-based actions wait until the spell has resolved (CR 704.3).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let minus = -2 * item.x as i32;
    pump_all_creatures(g, item.object, minus, minus);
    rad::each_player_gets(g, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::NUCLEAR_FALLOUT };
