use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "If its power was 3 or greater" (CR 603.4, 603.10a, 608.2h): its power as it last was on the battlefield.
fn its_power_was_3_or_greater(q: &dyn Query, asker: &Asker) -> bool {
    targets::power_or_last_known(q, asker.source) >= 3
}

/// "Create a 2/2 black Zombie Berserker creature token." (CR 111.1)
fn create_a_zombie_berserker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ZOMBIE_BERSERKER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, create_a_zombie_berserker, "When this creature dies, if its power was 3 or greater, create a 2/2 black Zombie Berserker creature token.").condition(its_power_was_3_or_greater)],
    ..oracle::DEATHKNELL_BERSERKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_BERSERKER];
