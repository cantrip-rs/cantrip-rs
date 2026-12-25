use cantrip_api::*;
use cantrip_mechanics::{sacrifice_one_of, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "Whenever this creature is dealt damage, sacrifice that many permanents" (CR 120.3, 701.21a): the controller of the ability
/// (the creature's controller as it triggered, CR 603.3a) sacrifices that many permanents of their choice, all of the permanents
/// they control when there are no more than that. The creature itself is one of them if they choose it.
fn sacrifice_that_many_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let much = item.matched_damage_amount();
    let player = item.controller;
    let permanents: Vec<ObjectId> = g.permanents_of(player);
    sacrifice_one_of(g, player, item.object, much, permanents)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        sacrifice_that_many_permanents,
        "Whenever this creature is dealt damage, sacrifice that many permanents.",
    )
    .damage_amount()],
    ..oracle::PHYREXIAN_NEGATOR
};
