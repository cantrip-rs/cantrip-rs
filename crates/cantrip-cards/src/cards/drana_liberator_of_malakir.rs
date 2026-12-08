use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each attacking creature you control." The creatures attacking as it resolves, all at once.
fn counters_on_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.is_attacking(id) && g.controller(id) == item.controller).collect();
    effects::counters_on_each(g, &attackers, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        counters_on_attackers,
        "Whenever Drana deals combat damage to a player, put a +1/+1 counter on each attacking creature you control.",
    )],
    ..oracle::DRANA_LIBERATOR_OF_MALAKIR
};
