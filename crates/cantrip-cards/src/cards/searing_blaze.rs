use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, history, targets};
use cantrip_oracle as oracle;

/// "Searing Blaze deals 1 damage to target player or planeswalker and 1 damage to target creature that player or that
/// planeswalker's controller controls." and "Landfall — If you had a land enter the battlefield under your control this
/// turn, Searing Blaze deals 3 damage to that player or planeswalker and 3 damage to that creature instead." (CR 120.3,
/// 608.2b, 608.2h): both at once, to each target still legal; the land is looked for as the spell resolves.
fn blaze(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let landfall = history::land_entered_under_control_this_turn(g.history(), item.controller);
    damage_each_target(g, item, if landfall { 3 } else { 1 });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER, target(targets::creature_controlled_by_first_target_or_its_controller)], blaze),
    ..oracle::SEARING_BLAZE
};
