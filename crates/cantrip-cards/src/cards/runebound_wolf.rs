use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets};
use cantrip_oracle as oracle;

/// "This creature deals damage equal to the number of Wolves and Werewolves you control to target opponent." (CR 120.3, 205.3m,
/// 608.2h): the permanents you control as the ability resolves that are either, one that is both counted once (the rulings).
fn deal_damage_for_wolves_and_werewolves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.permanents_of(item.controller).into_iter().filter(|&id| targets::is_wolf_or_werewolf(g, item.object, id)).count();
    damage_target(g, item, 0, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{R}, {T}"),
        deal_damage_for_wolves_and_werewolves,
        "{3}{R}, {T}: This creature deals damage equal to the number of Wolves and Werewolves you control to target opponent.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::RUNEBOUND_WOLF
};
