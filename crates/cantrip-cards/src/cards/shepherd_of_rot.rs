use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each player loses 1 life for each Zombie on the battlefield." (CR 608.2h, 119.3, 101.4, 612.1): the Zombies are counted once,
/// as the ability resolves, whoever controls them, a noncreature permanent with the creature type among them, the word read
/// through this ability's words. Every player, the controller among them, loses the life together, as one event.
fn each_player_loses_life_for_each_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let zombies = g.state().battlefield().iter().filter(|&&id| g.chars(id).has_subtype(zombie)).count() as i32;
    let losses: Vec<(PlayerId, i32)> = g.state().apnap().map(|player| (player, zombies)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, each_player_loses_life_for_each_zombie, "{T}: Each player loses 1 life for each Zombie on the battlefield.")],
    ..oracle::SHEPHERD_OF_ROT
};
