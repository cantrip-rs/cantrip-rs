use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::ARTIFACT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

const PAY_2_FOR_A_CONSTRUCT: Question = Question::new("CreateAConstruct", "pay {2} to create a 0/0 Construct token?", "", "Pay {2}", "Don't pay");

/// "You may pay {2}. If you do, create a 0/0 colorless Construct artifact creature token with 'This token gets +1/+1 for each
/// artifact you control.'" (CR 608.2d, 118.12, 111.1): asked once, as the trigger resolves, so it can't be paid twice for two
/// Constructs (the ruling).
fn pay_2_if_do_create_a_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY_2_FOR_A_CONSTRUCT)? {
        tokens::create(g, item.controller, &tokens::CONSTRUCT, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_SPELL_YOU_CAST,
        pay_2_if_do_create_a_construct,
        "Whenever you cast an artifact spell, you may pay {2}. If you do, create a 0/0 colorless Construct artifact creature token with \"This token gets +1/+1 for each artifact you control.\"",
    )],
    ..oracle::DIGSITE_ENGINEER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CONSTRUCT];
