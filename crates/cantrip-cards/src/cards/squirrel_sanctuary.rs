use cantrip_api::*;
use cantrip_mechanics::effects::return_this_to_hand;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::{NONTOKEN_CREATURE_YOU_CONTROL_DIES, THIS_ENTERS};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("ReturnThis", "pay {cost} to return {subject} to its owner's hand?", "", "Pay {cost}", "Leave it");

/// "Whenever a nontoken creature you control dies, you may pay {1}. If you do, return this enchantment to its owner's hand."
/// (CR 603.2, 608.2d, 118.12): the controller is asked to pay as the trigger resolves, and the enchantment returns only if they did.
fn pay_then_return_this_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        return_this_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_squirrel, "When this enchantment enters, create a 1/1 green Squirrel creature token."),
        triggered(
            NONTOKEN_CREATURE_YOU_CONTROL_DIES,
            pay_then_return_this_to_hand,
            "Whenever a nontoken creature you control dies, you may pay {1}. If you do, return this enchantment to its owner's hand.",
        ),
    ],
    ..oracle::SQUIRREL_SANCTUARY
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
