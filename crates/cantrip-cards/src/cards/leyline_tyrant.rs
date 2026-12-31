use cantrip_api::*;
use cantrip_mechanics::{effects, mana::your_unspent_mana_of, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "PayAnyAmountOfRed",
    "pay any amount of {R}?",
    "When you do, Leyline Tyrant deals that much damage to any target",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "You may pay any amount of {R}. When you do, ..." (CR 118.12, 603.12): how many {R} is chosen as they are paid, and the reflexive
/// ability triggers once for any amount above none, carrying it, its target chosen as it is put on the stack.
fn pay_any_amount_of_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let paid = g.may_pay_times(g.item_asker(item, you), item.object, mana("{R}"), ANY_NUMBER_OF_TIMES, &PAY)?;
    if paid > 0 {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(this, 0), Target::None, paid);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        pay_any_amount_of_red,
        "When this creature dies, you may pay any amount of {R}. When you do, it deals that much damage to any target.",
    )],
    delayed: &[delayed_trigger(effects::damage_first_target_x, "When you do, it deals that much damage to any target.").targets(&[targets::ANY])],
    mana_kept: &[your_unspent_mana_of::<{ Color::Red as usize }>],
    ..oracle::LEYLINE_TYRANT
};
