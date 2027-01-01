use cantrip_api::*;
use cantrip_mechanics::{choose, choose_color_for};
use cantrip_oracle as oracle;

/// "Choose a player. That player adds one mana of any color they choose." (CR 605.1a, 605.3b, 608.2d, 106.4): a mana ability of
/// its controller's, who chooses any player, themselves included, as it resolves; that player chooses the color and gets it.
fn a_chosen_player_adds_one(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let Some(player) = choose::player(g, asker.controller, asker.source, players, "adds one mana of any color", 1)? else { return Ok(()) };
    let color = choose_color_for(g, player, asker.source, ColorUse::AddMana)?;
    g.add_mana(player, color.mana(), 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_by(a_chosen_player_adds_one).yields_any(1), "{T}: Choose a player. That player adds one mana of any color they choose.")],
    ..oracle::SPECTRAL_SEARCHLIGHT
};
