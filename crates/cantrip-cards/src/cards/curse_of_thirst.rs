use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of enchanted player's upkeep, this Aura deals damage to that player equal to the number of Curses attached to
/// them." (CR 503.1a, 120.3): counted as the ability resolves (CR 608.2h), this one too while it is still there.
fn curses_attached_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let curses = attach::curses_attached_to(g, player).len() as u32;
    g.damage(item.object, Target::Player(player), curses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        curses_attached_damage,
        "At the beginning of enchanted player's upkeep, this Aura deals damage to that player equal to the number of Curses attached to them.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_THIRST
};
