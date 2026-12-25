use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "For each nontoken creature you controlled that died this turn, create a 2/2 black Zombie creature token." (CR 111.1, 700.4,
/// 603.10a): Tobias and every other nontoken creature that was under the ability's controller as it died, counted as the ability
/// resolves, so one that died in response counts too.
fn create_a_zombie_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let died = history::creatures_died_this_turn_that(g, Some(item.controller), |left| !g.obj(left.id).token);
    tokens::create(g, item.controller, &tokens::ZOMBIE, died as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, create_a_zombie_for_each, "When Tobias dies, for each nontoken creature you controlled that died this turn, create a 2/2 black Zombie creature token.")],
    ..oracle::TOBIAS_DOOMED_CONQUEROR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
