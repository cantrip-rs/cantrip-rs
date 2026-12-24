use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY_ONE_FOR_A_SPIRIT: Question = Question::new("SpiritToken", "pay {cost} to create a 1/1 white Spirit creature token with flying?", "", "Pay {cost}", "Don't pay");

/// "Whenever a creature an opponent controls dies, you may pay {1}. If you do, create a 1/1 white Spirit creature token with
/// flying." (CR 603.2, 118.12): the payment is asked as the ability resolves, and the token is made only if it is paid.
fn may_pay_one_for_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_ONE_FOR_A_SPIRIT)? {
        tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
        may_pay_one_for_a_spirit,
        "Whenever a creature an opponent controls dies, you may pay {1}. If you do, create a 1/1 white Spirit creature token with flying.",
    )],
    ..oracle::HAUNTED_LIBRARY
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
