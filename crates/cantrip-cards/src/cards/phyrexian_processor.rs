use cantrip_api::*;
use cantrip_mechanics::{choose, tokens};
use cantrip_oracle as oracle;

/// The X/X black Phyrexian Minion creature token, its size given as it is made (`tokens::create_sized`).
pub static PHYREXIAN_MINION: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Phyrexian Minion)
};

static PAY_QUESTION: Question = Question::new(
    "Pay",
    "pay {cost}?",
    "",
    "Pay {cost}",
    "Decline",
);

/// "As this artifact enters, pay any amount of life." The life paid is stored on the entering object (CR 614.1c, 118.1), so
/// the ability below can read it as X (CR 107.3).
fn as_this_enters_pay_any_life(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let payer = entering.controller;
    // Any amount the player could pay (CR 119.4, 119.8).
    let most = g.payable_resolution_life(payer);
    let selected = choose::number(g, payer, entering.object, 0, most, "Pay life")?;
    let paid = selected == 0
        || g.may_pay(
            g.enters_asker(entering, payer),
            entering.object,
            Cost::pay_life(selected),
            &PAY_QUESTION,
        )?;
    entering.chosen_number = Some(if paid { selected } else { 0 });
    Ok(())
}

/// "Create an X/X black Phyrexian Minion creature token, where X is the life paid as this artifact entered." (CR 111.4, 707.2).
/// The life is read back from the choice the enters step stored, as linked abilities (CR 607.2d), and the token is sized as it is made.
fn create_x_x_minion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = {
        let q: &dyn Query = g;
        q.state().chosen_number(q.text_linked(item.object)).unwrap_or(0) as i32
    };
    tokens::create_sized(g, item.object, item.controller, &PHYREXIAN_MINION, (x, x), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{4}").and(TAP),
            create_x_x_minion,
            "{4}, {T}: Create an X/X black Phyrexian Minion creature token, where X is the life paid as this artifact entered.",
        ),
    ],
    enters: Some(as_this_enters_pay_any_life),
    ..oracle::PHYREXIAN_PROCESSOR
};

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN_MINION];
