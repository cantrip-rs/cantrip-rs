use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets, triggers};
use cantrip_oracle as oracle;

/// "Draw a card, then you may put a creature card with mana value X or less from your hand onto the battlefield tapped and attacking,
/// where X is Paladin Elizabeth Taggerdy's power" (CR 508.4, 608.2c): X is the Paladin's power as the ability resolves, and the card
/// is judged by its mana value in the hand (X is 0 there, CR 107.3b). The "you may" is asked by the helper.
fn draw_then_put_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    let x = targets::power_or_last_known(g, item.object).max(0) as u32;
    hand::may_put_onto_battlefield_attacking(g, item.controller, item.object, |g, c| {
        g.chars(c).is(CardType::Creature) && g.mana_value(c) <= x
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        draw_then_put_attacking,
        "Whenever Paladin Elizabeth Taggerdy and at least two other creatures attack, draw a card, then you may put a creature card with mana value X or less from your hand onto the battlefield tapped and attacking, where X is Paladin Elizabeth Taggerdy's power.",
    )],
    ..oracle::PALADIN_ELIZABETH_TAGGERDY
};
