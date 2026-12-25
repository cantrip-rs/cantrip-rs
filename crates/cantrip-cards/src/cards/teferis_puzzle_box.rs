use cantrip_api::*;
use cantrip_mechanics::effects::hand_to_library_bottom_then_draw;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of each player's draw step, that player puts the cards in their hand on the bottom of their library in any order,
/// then draws that many cards." (CR 504.1, 603.2): that player - the one whose draw step began, whoever controls the Box - is the one
/// who orders and draws (`hand_to_library_bottom_then_draw`).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    hand_to_library_bottom_then_draw(g, player, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::STEP_BEGAN, triggers::each_players_draw_step),
        effect,
        "At the beginning of each player's draw step, that player puts the cards in their hand on the bottom of their library in any order, then draws that many cards.",
    )],
    ..oracle::TEFERIS_PUZZLE_BOX
};
