use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: You draw a card and lose 1 life. Then if your library has no cards in it, you win the game." (CR 121.1, 119.3): the draw
/// and the life loss happen first; the library is judged after them, so the card drawn last empties it and wins the game.
fn draw_then_win_if_library_is_empty(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_a_card_and_lose_1_life(g, item)?;
    if g.state().zone(Zone::library(item.controller)).len() == 0 {
        g.win_game(item.controller);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        draw_then_win_if_library_is_empty,
        "{T}: You draw a card and lose 1 life. Then if your library has no cards in it, you win the game. (You win even if you have 0 life or didn't draw a card.)",
    )],
    ..oracle::DOCTOR_DOOM_UNRIVALED
};
