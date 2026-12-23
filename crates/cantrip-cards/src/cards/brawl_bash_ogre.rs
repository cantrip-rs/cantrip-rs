use cantrip_api::*;
use cantrip_mechanics::{effects, pump, select, triggers};
use cantrip_oracle as oracle;

/// "You may sacrifice another creature. If you do, this creature gets +2/+2 until end of turn" (CR 608.2c-d): the sacrifice is
/// chosen as the ability resolves and may be declined; the pump comes only if a creature was actually sacrificed.
fn sacrifice_another_creature_for_plus_two_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::another_creature_permanents(select::up_to(1)))?.is_empty() {
        pump(g, item.object, item.object, 2, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        sacrifice_another_creature_for_plus_two_two,
        "Whenever this creature attacks, you may sacrifice another creature. If you do, this creature gets +2/+2 until end of turn.",
    )],
    ..oracle::BRAWL_BASH_OGRE
};
