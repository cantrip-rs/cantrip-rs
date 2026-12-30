use cantrip_api::*;
use cantrip_mechanics::targets::is_wolf_or_werewolf;
use cantrip_mechanics::tokens::{self, WOLF};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "For each creature you control that's a Wolf or a Werewolf, create a 2/2 green Wolf creature token" (CR 608.2h, 701.7a):
/// counted once as this resolves, each creature once whatever types it has, and all the tokens made at once.
fn a_wolf_for_each_wolf_or_werewolf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && is_wolf_or_werewolf(g, item.object, id))
        .count();
    tokens::create(g, item.controller, &WOLF, count as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        a_wolf_for_each_wolf_or_werewolf,
        "At the beginning of your upkeep, for each creature you control that's a Wolf or a Werewolf, create a 2/2 green Wolf creature token.",
    )],
    ..oracle::HOLLOWHENGE_OVERLORD
};

pub static EXTRA: &[&CardDef] = &[&WOLF];
