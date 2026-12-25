use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell, draw a card, then you may put a land card from your hand onto the battlefield." The draw
/// happens first, so the land may be the card just drawn (CR 608.2c).
fn draw_then_may_put_land_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, c| g.chars(c).is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_SPELL_YOU_CAST,
            draw_then_may_put_land_from_hand,
            "Whenever you cast a creature spell, draw a card, then you may put a land card from your hand onto the battlefield.",
        ),
        ability(cost("{3}").and(TAP), effects::return_first_target_to_hand, "{3}, {T}: Return target creature you control to its owner's hand.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::CHULANE_TELLER_OF_TALES
};
