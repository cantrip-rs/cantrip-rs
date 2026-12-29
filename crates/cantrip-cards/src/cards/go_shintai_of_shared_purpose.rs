use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create Spirit tokens?", "One for each Shrine you control", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, create a 1/1 colorless Spirit creature token for each Shrine you control." (CR 118.12,
/// 608.2h): no reflexive ability, so the Shrines are counted as this ability resolves, after the payment.
fn pay_for_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        return Ok(());
    }
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let x = permanents_with_subtype_you_control(g, item.controller, shrine) as u32;
    tokens::create(g, item.controller, &tokens::SPIRIT_1_1_COLORLESS, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        pay_for_spirits,
        "At the beginning of your end step, you may pay {1}. If you do, create a 1/1 colorless Spirit creature token for each Shrine you control.",
    )],
    ..oracle::GO_SHINTAI_OF_SHARED_PURPOSE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
