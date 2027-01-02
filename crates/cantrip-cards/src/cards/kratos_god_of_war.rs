use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each player's end step, Kratos deals damage to that player equal to the number of creatures that player
/// controls that didn't attack this turn." (CR 508.1, 120.3, 608.2h): counted as it resolves; a creature never declared as an
/// attacker this turn didn't attack, one put onto the battlefield attacking included (CR 508.4).
fn damage_for_each_creature_that_didnt_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let idle = g
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| g.controller(id) == player && g.chars(id).is(CardType::Creature) && !g.history().attacked_this_turn(id))
        .count() as u32;
    if idle > 0 {
        g.damage(item.object, Target::Player(player), idle);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::all_creatures, statics::have_haste, "All creatures have haste.")],
    abilities: &[triggered(
        triggers::EACH_PLAYERS_END_STEP,
        damage_for_each_creature_that_didnt_attack,
        "At the beginning of each player's end step, Kratos deals damage to that player equal to the number of creatures that player controls that didn't attack this turn.",
    )],
    ..oracle::KRATOS_GOD_OF_WAR
};
