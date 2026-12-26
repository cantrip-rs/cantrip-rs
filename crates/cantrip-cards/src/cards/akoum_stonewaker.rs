use cantrip_api::*;
use cantrip_mechanics::triggers::LANDFALL;
use cantrip_mechanics::{delayed, tokens};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayForElemental", "pay {cost} to create a 3/1 red Elemental?", "", "Pay {cost}", "Don't");

/// "Landfall \u{2014} Whenever a land you control enters, you may pay {2}{R}. If you do, create a 3/1 red Elemental creature token
/// with trample and haste. Exile that token at the beginning of the next end step." (CR 118.12, 603.7): asked of the controller as
/// the ability resolves; the token is made only if the payment is made (CR 118.12). Its delayed ability carries the token and exiles
/// it at the next end step, if it is still on the battlefield as it was made (CR 603.7c, 400.7).
fn landfall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}{R}"), &PAY)? {
        let created = tokens::create(g, item.controller, &tokens::ELEMENTAL_3_1_RED_TRAMPLE_HASTE, 1)?;
        delayed::at_next_end_step_about(g, item, 0, &created);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        landfall,
        "Landfall \u{2014} Whenever a land you control enters, you may pay {2}{R}. If you do, create a 3/1 red Elemental creature token with trample and haste. Exile that token at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile that token at the beginning of the next end step.")],
    ..oracle::AKOUM_STONEWAKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_3_1_RED_TRAMPLE_HASTE];
