use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayToCopy", "pay {cost} to create a token that's a copy of {subject}?", "It gains haste and is exiled at the next end step", "Pay {cost}", "Don't pay");

/// "You may pay {R}. If you do, create a token that's a copy of that creature. That token gains haste. Exile it at the beginning of the next
/// end step" (CR 118.12, 608.2h): a creature that has left is copied as it last was.
fn pay_for_a_hasty_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), creature, cost("{R}"), &PAY)? {
        return Ok(());
    }
    let values = g.copiable_values(creature);
    copy::create_token_copy_with_haste_exiled_at_end_step(g, item, values, 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::nontoken_you_control_enters::<{ CardType::Creature as u8 }>),
        pay_for_a_hasty_copy,
        "Whenever a nontoken creature you control enters, you may pay {R}. If you do, create a token that's a copy of that creature. That token gains haste. Exile it at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::FLAMESHADOW_CONJURING
};
