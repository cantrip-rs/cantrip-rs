use cantrip_api::*;
use cantrip_mechanics::{targets, triggers, vanishing};
use cantrip_oracle as oracle;

/// "Enchanted permanent's controller sacrifices it" (CR 701.21a): the permanent this Aura was attached to as it left (CR 608.2h), if it is
/// still on the battlefield (CR 400.7), sacrificed by whoever controls it as the ability resolves.
fn enchanted_permanents_controller_sacrifices_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = g.obj(item.object).attached_to
        && targets::permanent(g, permanent)
    {
        g.sacrifice(g.controller(permanent), &[permanent]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    enters: Some(vanishing::enters::<3>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(
            triggers::THIS_LEAVES,
            enchanted_permanents_controller_sacrifices_it,
            "When this Aura leaves the battlefield, enchanted permanent's controller sacrifices it.",
        ),
    ],
    ..oracle::REALITY_ACID
};
