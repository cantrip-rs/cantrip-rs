use cantrip_api::*;
use cantrip_mechanics::{choose, targets::filters};
use cantrip_oracle as oracle;

/// "A player of your choice adds {C}" (CR 605.1a, 605.3b, 608.2d, 106.4): a mana ability of its controller's, who chooses the player
/// as it resolves, themselves included; the mana goes to that player's pool.
fn a_player_of_your_choice_adds_colorless(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let Some(player) = choose::player(g, asker.controller, asker.source, players, "adds {C}", 1)? else { return Ok(()) };
    g.add_mana(player, Mana::C, 1);
    Ok(())
}

/// "Untap this artifact during each other player's untap step" (CR 502.3, 611.3a): the rule is true of this artifact only.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::C).by(a_player_of_your_choice_adds_colorless), "{T}: A player of your choice adds {C}.")],
    untap_in_others_untap_steps: &[filters::this_permanent],
    ..oracle::VICTORY_CHIMES
};
