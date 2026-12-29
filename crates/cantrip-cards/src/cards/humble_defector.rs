use cantrip_api::*;
use cantrip_mechanics::{targets, your_turn};
use cantrip_oracle as oracle;

/// "Draw two cards. Target opponent gains control of this creature." (CR 121.1, 608.2b, 611.2a): you draw, then the
/// opponent takes control for good. With the target illegal the whole ability does nothing (CR 608.2b); a creature that has
/// left the battlefield is not taken, and you still draw (the ruling).
fn draw_two_then_opponent_gains_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    g.draw(item.controller, 2);
    g.end_sentence();
    g.gain_control(item.object, item.object, opponent, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        draw_two_then_opponent_gains_control,
        "{T}: Draw two cards. Target opponent gains control of this creature. Activate only during your turn.",
    )
    .targets(&[targets::OPPONENT])
    .condition(your_turn)],
    ..oracle::HUMBLE_DEFECTOR
};
