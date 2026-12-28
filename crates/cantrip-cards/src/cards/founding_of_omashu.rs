use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// I: "Create two 1/1 white Ally creature tokens" (CR 111.1): both at once, under the Saga's controller.
fn create_two_allies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ALLY, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, create_two_allies, "I \u{2014} Create two 1/1 white Ally creature tokens."),
        // II: "You may discard a card. If you do, draw a card." (CR 701.9, 121.1): nothing is drawn unless a card was discarded.
        chapter(2, |g, item| effects::may_discard_to_draw(g, item, 1), "II \u{2014} You may discard a card. If you do, draw a card."),
        // III: "Creatures you control get +1/+0 until end of turn." (CR 611.2a, 611.2c, 514.2).
        chapter(3, effects::creatures_you_control_get::<1, 0>, "III \u{2014} Creatures you control get +1/+0 until end of turn."),
    ],
    ..oracle::FOUNDING_OF_OMASHU
};

pub static EXTRA: &[&CardDef] = &[&tokens::ALLY];
