use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw a card. Target player mills a card" (CR 608.2c): in that order, so the card drawn is not the one you mill if you target
/// yourself. With the player an illegal target the ability doesn't resolve and you draw nothing (CR 608.2b, the ruling).
fn draw_then_target_player_mills(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.draw(item.controller, 1);
    g.end_sentence();
    g.mill(player, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), draw_then_target_player_mills, "+1: Draw a card. Target player mills a card.").targets(&[targets::PLAYER]),
        ability(loyalty(0), effects::target_player_mills::<10>, "0: Target player mills ten cards.").targets(&[targets::PLAYER]),
        ability(loyalty(-7), effects::target_players_each_draw::<20>, "\u{2212}7: Any number of target players each draw twenty cards.")
            .targets(&[targets::PLAYER.between(0, TargetSpec::ANY_NUMBER)]),
    ],
    ..oracle::JACE_MEMORY_ADEPT
};
