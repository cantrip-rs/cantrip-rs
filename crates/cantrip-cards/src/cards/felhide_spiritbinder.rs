use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayToCopy", "pay {cost} to create a token that's a copy of {subject}?", "It gains haste and is exiled at the next end step", "Pay {cost}", "Don't pay");

/// "You may pay {1}{R}. If you do, create a token that's a copy of another target creature, except it's an enchantment in addition to its
/// other types. It gains haste. Exile it at the beginning of the next end step" (CR 118.12, 707.9b): nothing, and nothing asked, once the
/// target is illegal (CR 608.2b).
fn pay_for_an_enchanted_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), creature, cost("{1}{R}"), &PAY)? {
        return Ok(());
    }
    let values = g.copiable_values(creature).with_type(CardType::Enchantment);
    copy::create_token_copy_with_haste_exiled_at_end_step(g, item, values, 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        pay_for_an_enchanted_copy,
        "Inspired \u{2014} Whenever this creature becomes untapped, you may pay {1}{R}. If you do, create a token that's a copy of another target creature, except it's an enchantment in addition to its other types. It gains haste. Exile it at the beginning of the next end step.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::FELHIDE_SPIRITBINDER
};
