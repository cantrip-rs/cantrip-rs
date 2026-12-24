use cantrip_api::*;
use cantrip_mechanics::{effects, hand, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control attacks alone, draw a card. Then you may put a creature card with mana value 3 or less from
/// your hand onto the battlefield. It enters tapped and attacking and gains indestructible until end of turn." The card
/// is chosen from the hand the draw left (CR 608.2c). The creature put was never declared as an
/// attacker (CR 508.4), so it is judged in the hand (CR 107.3g, 202.3), and it gains indestructible only if it was put.
fn draw_then_put_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 1);
    if let Some(put) = hand::may_put_onto_battlefield_attacking(g, you, item.object, |g, c| {
        g.chars(c).is(CardType::Creature) && g.mana_value(c) <= 3
    })? {
        effects::gain_indestructible_until_end_of_turn(g, item.object, put);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ATTACKS_ALONE,
        draw_then_put_attacking,
        "Whenever a creature you control attacks alone, draw a card. Then you may put a creature card with mana value 3 or less from your hand onto the battlefield. It enters tapped and attacking and gains indestructible until end of turn.",
    )],
    ..oracle::NICK_FURY_SPYMASTER
};
