use cantrip_api::*;
use cantrip_mechanics::{choose, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, choose a player. That player adds two mana of any one color they choose." The controller
/// chooses the player among all of them, without targeting (CR 608.2d); the chosen player picks the color as the ability
/// resolves (CR 106.1b, 106.4), and the two mana go into that player's pool.
fn choose_a_player_adds_two_of_one_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let Some(player) = choose::player(g, item.controller, item.object, players, "adds two mana", 2)? else { return Ok(()) };
    let color = cantrip_mechanics::choose_color_for(g, player, item.object, ColorUse::AddMana)?;
    g.add_mana(player, color.mana(), 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        choose_a_player_adds_two_of_one_color,
        "When this creature enters, choose a player. That player adds two mana of any one color they choose.",
    )
    .produces_mana()],
    ..oracle::STADIUM_VENDORS
};
