use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 1/1 red Goblin creature token with haste?", "", "Pay {cost}", "Don't");

/// "Create a 1/1 red Goblin creature token with haste." (CR 111.4, 702.10): a token of its own, since the Goblin the other cards
/// make has no haste.
pub static GOBLIN_HASTE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Goblin)
};

/// "You may pay {1}. If you do, create a 1/1 red Goblin creature token with haste." (CR 118.12, 608.2c): the payment is asked as
/// the trigger resolves, and the token is made only if it was paid.
fn pay_for_a_hasty_goblin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        tokens::create(g, item.controller, &GOBLIN_HASTE, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONCREATURE_SPELL_YOU_CAST,
        pay_for_a_hasty_goblin,
        "Whenever you cast a noncreature spell, you may pay {1}. If you do, create a 1/1 red Goblin creature token with haste.",
    )],
    ..oracle::GOBLINSLIDE
};

pub static EXTRA: &[&CardDef] = &[&GOBLIN_HASTE];
