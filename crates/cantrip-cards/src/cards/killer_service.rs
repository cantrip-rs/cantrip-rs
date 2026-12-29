use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

static PAY_AND_SACRIFICE: Question = Question::new("Pay", "pay {cost} and sacrifice a token?", "Create a 4/4 green Rhino Warrior creature token", "Pay {cost}", "Don't pay").no_default();

/// "When this enchantment enters, create a number of Food tokens equal to the number of opponents you have" (CR 111.10b, 608.2h).
fn create_food_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &tokens::FOOD, opponents)?;
    Ok(())
}

/// "At the beginning of your end step, you may pay {2} and sacrifice a token. If you do, create a 4/4 green Rhino Warrior creature
/// token" (CR 118.12, 603.2): both are paid together as the ability resolves, any token among the ones you control (ruling), and
/// the Rhino is made only if they were.
fn pay_and_sacrifice_a_token_for_a_rhino(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payment = cost("{2}").and(sacrifice(1, targets::token_you_control));
    if g.may_pay(g.item_asker(item, item.controller), item.object, payment, &PAY_AND_SACRIFICE)? {
        tokens::create(g, item.controller, &tokens::RHINO_WARRIOR, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_food_for_each_opponent,
            "When this enchantment enters, create a number of Food tokens equal to the number of opponents you have.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            pay_and_sacrifice_a_token_for_a_rhino,
            "At the beginning of your end step, you may pay {2} and sacrifice a token. If you do, create a 4/4 green Rhino Warrior creature token.",
        ),
    ],
    ..oracle::KILLER_SERVICE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD, &tokens::RHINO_WARRIOR];
