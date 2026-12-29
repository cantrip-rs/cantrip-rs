use cantrip_api::*;
use cantrip_mechanics::{domain, effects, triggers};
use cantrip_oracle as oracle;

/// "Domain \u{2014} At the beginning of each player's upkeep, that player gains 1 life for each basic land type among lands they control. Then this
/// enchantment deals 3 damage to that player." The player is the subject of the trigger; the count is made for that player.
fn gain_per_type_then_three_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let n = domain::count(g, player) as i32;
    g.gain_life(player, n);
    g.end_sentence();
    effects::damage_that_player(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        gain_per_type_then_three_damage,
        "Domain \u{2014} At the beginning of each player's upkeep, that player gains 1 life for each basic land type among lands they control. Then this enchantment deals 3 damage to that player.",
    )],
    ..oracle::COLLAPSING_BORDERS
};
