use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{effects, select};
use cantrip_oracle as oracle;

/// "You may sacrifice another creature. If you do, this creature gets +2/+2 and gains trample until end of turn" (CR 608.2c, 701.21):
/// the sacrifice is chosen as the ability resolves, and the pump follows only if a creature was sacrificed.
fn sacrifice_another_creature_for_a_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::another_creature_permanents(select::up_to(1)))?.is_empty() {
        effects::this_gets_and_gains_trample::<2, 2>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        sacrifice_another_creature_for_a_pump,
        "At the beginning of combat on your turn, you may sacrifice another creature. If you do, this creature gets +2/+2 and gains trample until end of turn.",
    )],
    ..oracle::DIRE_FLEET_WARMONGER
};
