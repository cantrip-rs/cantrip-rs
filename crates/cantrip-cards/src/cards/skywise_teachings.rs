use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 2/2 blue Djinn Monk creature token with flying?", "", "Pay {cost}", "Don't");

/// "You may pay {1}{U}. If you do, create a 2/2 blue Djinn Monk creature token with flying." (CR 118.12, 608.2c): the payment is
/// asked as the trigger resolves, and one payment makes one token (ruling 2017-11-17).
fn pay_for_a_djinn_monk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{U}"), &PAY)? {
        tokens::create(g, item.controller, &tokens::DJINN_MONK, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONCREATURE_SPELL_YOU_CAST,
        pay_for_a_djinn_monk,
        "Whenever you cast a noncreature spell, you may pay {1}{U}. If you do, create a 2/2 blue Djinn Monk creature token with flying.",
    )],
    ..oracle::SKYWISE_TEACHINGS
};

pub static EXTRA: &[&CardDef] = &[&tokens::DJINN_MONK];
