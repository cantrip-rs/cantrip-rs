use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "PayAnyNumberOfTimes",
    "pay {1}{U} any number of times?",
    "When you do, put that many +1/+1 counters on it, then up to that many other target artifacts, creatures, and/or enchantments phase out",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

fn other_artifact_creature_or_enchantment(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && targets::artifact_creature_or_enchantment_filter(q, asker, t)
}

/// "You may pay {1}{U} any number of times. When you pay this cost one or more times, ..." (CR 118.12, 603.12a): one payment
/// whose number of times is chosen as it is paid, and one reflexive ability that counts them.
fn pay_any_number_of_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let paid = g.may_pay_times(g.item_asker(item, you), item.object, mana("{1}{U}"), ANY_NUMBER_OF_TIMES, &PAY)?;
    if paid > 0 {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(this, 0), Target::None, paid);
    }
    Ok(())
}

/// "Put that many +1/+1 counters on this creature, then up to that many other target [permanents] phase out" (CR 608.2c): that
/// many counters whatever number of targets was chosen, then the targets still legal phase out together.
fn counters_then_phase_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::x_plus_one_counters_on_this(g, item)?;
    let chosen = targets::legal_objects(g, item);
    g.phase_out(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        pay_any_number_of_times,
        "When this creature enters, you may pay {1}{U} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then up to that many other target artifacts, creatures, and/or enchantments phase out.",
    )],
    delayed: &[delayed_trigger(
        counters_then_phase_out,
        "When you pay this cost one or more times, put that many +1/+1 counters on this creature, then up to that many other target artifacts, creatures, and/or enchantments phase out.",
    )
    .targets(&[target(other_artifact_creature_or_enchantment).between(0, TargetSpec::COUNTED)])],
    ..oracle::SPECTRAL_ADVERSARY
};
