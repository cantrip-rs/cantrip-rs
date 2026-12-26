use cantrip_api::*;
use cantrip_mechanics::{attach, fading, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy enchanted creature. That creature can't be regenerated." (CR 701.8a, 701.19c): the creature this Aura was attached to as it
/// left (CR 608.2h), if it is still on the battlefield (CR 400.7).
fn destroy_enchanted_creature_no_regen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to
        && targets::permanent(g, creature)
    {
        g.destroy_no_regen(creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        plus_pt::<3, 2>,
        "Enchanted creature gets +3/+2.",
    )],
    enchant: Some(targets::CREATURE),
    enters: Some(fading::enters::<1>),
    abilities: &[
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Parallax Dementia. If you can't, sacrifice it."),
        triggered(
            triggers::THIS_LEAVES,
            destroy_enchanted_creature_no_regen,
            "When this Aura leaves the battlefield, destroy enchanted creature. That creature can't be regenerated.",
        ),
    ],
    ..oracle::PARALLAX_DEMENTIA
};
