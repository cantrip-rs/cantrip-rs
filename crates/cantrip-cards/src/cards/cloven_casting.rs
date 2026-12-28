use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a multicolored instant or sorcery spell" (CR 603.2, 105.2b): a spell its controller casts that is two or more
/// colors on the stack and is an instant or sorcery. A spell another player casts does not count.
fn multicolored_instant_or_sorcery_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::multicolored_spell_you_cast(q, me, event)?;
    triggers::you_cast_instant_or_sorcery(q, me, event)
}

/// "You may pay {1}. If you do, copy that spell. You may choose new targets for the copy" (CR 707.10, 118.12): the payment is asked as
/// the trigger resolves (CR 608.2d), and only a payment copies the spell.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, multicolored_instant_or_sorcery_you_cast),
        |g, item| copy::may_pay_then_copy_the_cast_spell(g, item, cost("{1}")),
        "Whenever you cast a multicolored instant or sorcery spell, you may pay {1}. If you do, copy that spell. You may choose new targets for the copy.",
    )],
    ..oracle::CLOVEN_CASTING
};
