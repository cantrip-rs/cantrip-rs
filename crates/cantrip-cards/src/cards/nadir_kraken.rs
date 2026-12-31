use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "A 1/1 blue Tentacle creature token" (CR 111.3, 111.4). Only this card prints it, so it is defined here.
pub static BLUE_TENTACLE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Tentacle)
};

/// "Whenever you draw a card, you may pay {1}. If you do, put a +1/+1 counter on this creature and create a 1/1 blue
/// Tentacle creature token." (CR 118.12): the controller is asked as the ability resolves; both happen or neither.
fn pay_for_counter_and_tentacle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_FOR_KRAKEN)? {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
        tokens::create(g, item.controller, &BLUE_TENTACLE, 1)?;
    }
    Ok(())
}

static PAY_FOR_KRAKEN: Question = Question::new(
    "KrakenPay",
    "pay {cost} to put a +1/+1 counter on this creature and create a 1/1 blue Tentacle creature token?",
    "",
    "Pay {cost}",
    "Don't pay",
);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DRAW_A_CARD,
        pay_for_counter_and_tentacle,
        "Whenever you draw a card, you may pay {1}. If you do, put a +1/+1 counter on this creature and create a 1/1 blue Tentacle creature token.",
    )],
    ..oracle::NADIR_KRAKEN
};

pub static EXTRA: &[&CardDef] = &[&BLUE_TENTACLE];
