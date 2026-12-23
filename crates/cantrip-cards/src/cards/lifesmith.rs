use cantrip_api::*;
use cantrip_mechanics::triggers::ARTIFACT_SPELL_YOU_CAST;
use cantrip_oracle as oracle;

const PAY_1_TO_GAIN_3: Question = Question::new("GainThreeLife", "pay {1} to gain 3 life?", "", "Pay {1}", "Don't pay");

/// "You may pay {1}. If you do, you gain 3 life." (CR 608.2d, 118.12, 119.3): as the trigger resolves, its controller is asked
/// whether to pay {1}, and gains 3 life only if they paid it.
fn pay_1_if_do_gain_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_1_TO_GAIN_3)? {
        g.gain_life(item.controller, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_SPELL_YOU_CAST,
        pay_1_if_do_gain_3,
        "Whenever you cast an artifact spell, you may pay {1}. If you do, you gain 3 life.",
    )],
    ..oracle::LIFESMITH
};
