use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: Each player draws a card for each charge counter on this artifact." (CR 121.1): the count is read as it
/// resolves, from the Atlas as it last existed if it has left (CR 608.2h).
fn each_player_draws_per_charge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let charges = g.obj(item.object).counters(CounterKind::Charge).max(0) as u32;
    effects::each_player_draws_that_many(g, charges);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::charge_counters_on_self::<1>, "{T}: Put a charge counter on this artifact."),
        ability(TAP, each_player_draws_per_charge, "{T}: Each player draws a card for each charge counter on this artifact."),
    ],
    ..oracle::OTHERWORLD_ATLAS
};
