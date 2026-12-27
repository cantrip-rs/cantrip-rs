use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, enchanted creature's controller sacrifices it and you create a 1/1 colorless Phyrexian Myr
/// artifact creature token." (CR 603.2, 701.21a): the creature this Aura is attached to as the ability resolves, or
/// was attached to as it left the battlefield (CR 608.2h). Its controller, not the Aura's, sacrifices it. The Myr does not depend
/// on the sacrifice, so it is created though the creature has left by then (CR 608.2c, 609.3).
fn sacrifice_enchanted_creature_and_create_a_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to.filter(|&id| g.is_on_battlefield(id)) {
        g.sacrifice(g.controller(creature), &[creature]);
    }
    tokens::create(g, item.controller, &tokens::PHYREXIAN_MYR, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MYR];

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_enchanted_creature_and_create_a_myr,
        "At the beginning of your upkeep, enchanted creature's controller sacrifices it and you create a 1/1 colorless Phyrexian Myr artifact creature token.",
    )],
    ..oracle::PARASITIC_IMPLANT
};
