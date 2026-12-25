use cantrip_api::*;
use cantrip_mechanics::{casualty, library};
use cantrip_oracle as oracle;

/// "X can't be greater than the number of players in the game" (CR 601.2b, 800.4a): a player who has lost has left the game,
/// so is not counted.
fn players_in_the_game(q: &dyn Query, _: &Asker, _: &[Target]) -> u32 {
    q.state().seats().filter(|&p| q.state().in_game(p)).count() as u32
}

/// "Reveal cards from the top of your library until you reveal X land cards. Put those land cards onto the battlefield tapped
/// and the rest on the bottom of your library in a random order" (CR 701.20, 107.3a): X is the value announced for the spell,
/// read as it resolves (CR 608.2h).
fn reveal_x_lands_onto_battlefield_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = casualty::x(g, item) as usize;
    library::reveal_until_lands_onto_battlefield_tapped(g, item.controller, x)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reveal_x_lands_onto_battlefield_tapped),
    x_rule: Some(XRule::AtMost(players_in_the_game)),
    ..oracle::OPEN_THE_WAY
};
