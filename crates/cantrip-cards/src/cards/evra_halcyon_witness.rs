use cantrip_api::*;
use cantrip_mechanics::exchange::{self, Stat};
use cantrip_oracle as oracle;

/// "Exchange your life total with Evra's power" (CR 701.12g). Nothing happens if Evra has left the battlefield.
fn exchange_life_with_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exchange::life_total_with_value(g, item.controller, item.object, Stat::Power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}"), exchange_life_with_power, "{4}: Exchange your life total with Evra's power.")],
    ..oracle::EVRA_HALCYON_WITNESS
};
