use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 4/4 green Fungus Beast creature token with trample?", "", "Pay {cost}", "Don't");

/// "Create a 4/4 green Fungus Beast creature token with trample." (CR 111.4, 702.19). Its own token: the Beast other cards make
/// has no Fungus subtype.
pub static FUNGUS_BEAST: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Trample]),
    text: "Trample",
    ..token!(Fungus Beast)
};

/// "Whenever you gain life, you may pay {2}. If you do, create a 4/4 green Fungus Beast creature token with trample." (CR 118.12,
/// 608.2c): the payment is asked as the ability resolves, and the token is made only if it was paid. Each life gain event triggers it
/// once (CR 603.2c), however much life it gained.
fn pay_for_a_fungus_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY)? {
        tokens::create(g, item.controller, &FUNGUS_BEAST, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_GAIN_LIFE,
        pay_for_a_fungus_beast,
        "Whenever you gain life, you may pay {2}. If you do, create a 4/4 green Fungus Beast creature token with trample.",
    )],
    ..oracle::TRUDGE_GARDEN
};

pub static EXTRA: &[&CardDef] = &[&FUNGUS_BEAST];
