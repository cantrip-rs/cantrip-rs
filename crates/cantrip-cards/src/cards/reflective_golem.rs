use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell that targets only this creature" (CR 115.1, 601.2c): every target the spell was
/// announced with is this creature, however many times it was chosen, and there is one. A spell another player casts does not count.
fn instant_or_sorcery_targeting_only_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_instant_or_sorcery(q, me, event)?;
    let (_, target) = targets::spell_targeting_only_one_object(q, fired.subject.object()?)?;
    (target == me.source).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, instant_or_sorcery_targeting_only_this),
        |g, item| copy::may_pay_then_copy_the_cast_spell(g, item, cost("{2}")),
        "Whenever you cast an instant or sorcery spell that targets only this creature, you may pay {2}. If you do, copy that spell. You may choose new targets for the copy.",
    )],
    ..oracle::REFLECTIVE_GOLEM
};
