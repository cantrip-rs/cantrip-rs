use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 2/2 colorless Robot Villain artifact creature token?", "", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, create a 2/2 colorless Robot Villain artifact creature token" (CR 118.12): the payment is chosen as
/// the ability resolves, once for each connive.
fn may_pay_for_a_robot_villain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        tokens::create(g, item.controller, &tokens::ROBOT_VILLAIN, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::this_connives,
            "Whenever Ultron attacks, he connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)",
        ),
        triggered(
            triggers::CREATURE_YOU_CONTROL_CONNIVES,
            may_pay_for_a_robot_villain,
            "Whenever a creature you control connives, you may pay {1}. If you do, create a 2/2 colorless Robot Villain artifact creature token.",
        ),
    ],
    ..oracle::ULTRON_UNLIMITED
};

pub static EXTRA: &[&CardDef] = &[&tokens::ROBOT_VILLAIN];
