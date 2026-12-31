use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new("PayToDraw", "pay {X}{W}{U}{B}?", "If you do, draw X cards", "Pay {cost}", "Don't pay").no_default();

const PAY_FOUR_LIFE: Question = Question::new(
    "PayFourLifeForKnights",
    "pay 4 life to create Vampire Knight tokens?",
    "If you do, create a 1/1 black Vampire Knight token with lifelink for each card you've drawn this turn",
    "Pay 4 life",
    "Don't pay",
);

/// "Whenever Elenda and Azor attacks, you may pay {X}{W}{U}{B}. If you do, draw X cards." X is chosen as the cost is paid (CR 107.3f),
/// 0 included; paying is the "if you do" (CR 118.12).
fn pay_x_draw_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(x) = g.may_pay_x(g.item_asker(item, you), item.object, cost("{X}{W}{U}{B}"), PayX::ANY, &PAY_X)? else { return Ok(()) };
    g.draw(you, x);
    Ok(())
}

/// "At the beginning of each end step, you may pay 4 life. If you do, create a number of 1/1 black Vampire Knight creature tokens with
/// lifelink equal to the number of cards you've drawn this turn." The controller of the source pays and gets the tokens, whichever
/// player's end step it is (CR 603.2, 608.2h). The count is read as the ability resolves.
fn pay_four_life_for_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.may_pay(g.item_asker(item, you), item.object, life(4), &PAY_FOUR_LIFE)? {
        let drawn = history::drawn_this_turn(g, you) as u32;
        tokens::create(g, you, &tokens::VAMPIRE_KNIGHT, drawn)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(triggers::THIS_ATTACKS, pay_x_draw_x, "Whenever Elenda and Azor attacks, you may pay {X}{W}{U}{B}. If you do, draw X cards."),
        triggered(
            triggers::EACH_END_STEP,
            pay_four_life_for_knights,
            "At the beginning of each end step, you may pay 4 life. If you do, create a number of 1/1 black Vampire Knight creature tokens with lifelink equal to the number of cards you've drawn this turn.",
        ),
    ],
    ..oracle::ELENDA_AND_AZOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_KNIGHT];
