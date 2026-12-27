use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 2/2 black Phyrexian Zombie creature token" (CR 111.1).
fn create_a_phyrexian_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PHYREXIAN_ZOMBIE, 1)?;
    Ok(())
}

/// "Whenever a source deals damage to this creature, create a 2/2 black Phyrexian Zombie creature token" (CR 603.2, 120.3, 111.1).
/// The trigger is on the damage event, so a source that kills this creature still makes the token.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::a_source_deals_damage_to_this),
        create_a_phyrexian_zombie,
        "Whenever a source deals damage to this creature, create a 2/2 black Phyrexian Zombie creature token.",
    )],
    ..oracle::NESTED_GHOUL
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_ZOMBIE];
