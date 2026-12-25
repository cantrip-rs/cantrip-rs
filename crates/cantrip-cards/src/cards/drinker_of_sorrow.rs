use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers::THIS_DEALS_COMBAT_DAMAGE;
use cantrip_oracle as oracle;

/// "Sacrifice a permanent" (CR 701.21a): the creature's controller chooses any permanent they control, including this creature itself
/// (CR 701.21a). This triggers on combat damage to any object or player, not only to a player, and once
/// however many it damages at one time (CR 603.2c, the ruling of 2004-10-04).
fn controller_sacrifices_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    sacrifice_chosen(g, player, item.object, 1, |_| true).map(drop)
}

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[triggered(
        THIS_DEALS_COMBAT_DAMAGE,
        controller_sacrifices_a_permanent,
        "Whenever this creature deals combat damage, sacrifice a permanent.",
    )
    .once_per_batch()],
    ..oracle::DRINKER_OF_SORROW
};
