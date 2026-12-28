use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::ARTIFACT_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

const PAY_1_FOR_A_MYR: Question = Question::new("CreateAMyr", "pay {1} to create a 1/1 Myr token?", "", "Pay {1}", "Don't pay");

/// "You may pay {1}. If you do, create a 1/1 colorless Myr artifact creature token." (CR 608.2d, 118.12, 111.1): asked once, as
/// the trigger resolves, so it can't be paid twice for two Myr (the ruling).
fn pay_1_if_do_create_a_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_1_FOR_A_MYR)? {
        tokens::create(g, item.controller, &tokens::MYR, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_SPELL_YOU_CAST,
        pay_1_if_do_create_a_myr,
        "Whenever you cast an artifact spell, you may pay {1}. If you do, create a 1/1 colorless Myr artifact creature token.",
    )],
    ..oracle::MYRSMITH
};

pub static EXTRA: &[&CardDef] = &[&tokens::MYR];
