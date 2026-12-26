use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_oracle as oracle;

/// "{X}: Equipped creature gets +X/+0 until end of turn" (CR 613.4c, 611.2a): X is the amount paid as the ability resolves, and the
/// bonus goes to whichever creature the Whip is attached to at that moment, or, if the Whip has left the battlefield by then, the one it
/// was attached to as it left (CR 608.2h); with nothing attached it does nothing.
fn equipped_creature_gets_plus_x_zero_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to {
        cantrip_mechanics::pump(g, item.object, creature, item.x as i32, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{X}"),
            equipped_creature_gets_plus_x_zero_until_end_of_turn,
            "{X}: Equipped creature gets +X/+0 until end of turn.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::DEMONSPINE_WHIP
};
