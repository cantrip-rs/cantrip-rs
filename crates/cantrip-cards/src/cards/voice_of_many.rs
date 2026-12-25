use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Draw a card for each opponent who controls fewer creatures than you" (CR 121.1, 608.2h): each side's creatures are counted
/// as this ability resolves, the Voice among yours; one card per opponent with fewer, in any number of opponents.
fn draw_a_card_for_each_opponent_who_controls_fewer_creatures_than_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let yours = creatures_you_control(g, item.controller);
    let fewer = g.state().opponents(item.controller).filter(|&opponent| creatures_you_control(g, opponent) < yours).count();
    g.draw(item.controller, fewer as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        draw_a_card_for_each_opponent_who_controls_fewer_creatures_than_you,
        "When this creature enters, draw a card for each opponent who controls fewer creatures than you.",
    )],
    ..oracle::VOICE_OF_MANY
};
