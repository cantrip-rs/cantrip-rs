use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "PayAnyNumberOfTimes",
    "pay {1}{G} any number of times?",
    "When you do, put that many +1/+1 counters on it, then up to that many target lands you control become 3/3 Wolf creatures with haste",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "You may pay {1}{G} any number of times. When you pay this cost one or more times, ..." (CR 118.12, 603.12a): one payment
/// whose number of times is chosen as it is paid, and one reflexive ability that counts them.
fn pay_any_number_of_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let paid = g.may_pay_times(g.item_asker(item, you), item.object, mana("{1}{G}"), ANY_NUMBER_OF_TIMES, &PAY)?;
    if paid > 0 {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(this, 0), Target::None, paid);
    }
    Ok(())
}

/// "Put that many +1/+1 counters on this creature, then up to that many target lands you control become 3/3 Wolf creatures with
/// haste that are still lands." (CR 608.2c, 205.1b, 613.4b): that many counters whatever number of lands was chosen, then the
/// lands still legal become them, for good, keeping their types, subtypes and abilities.
fn counters_then_animate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::x_plus_one_counters_on_this(g, item)?;
    g.end_sentence();
    let lands = targets::legal_objects(g, item);
    let animation = Animation {
        power: 3,
        toughness: 3,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Wolf)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    };
    instruction(g, |g| {
        for land in lands {
            animate(g, item.object, land, &animation, Duration::Indefinite);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        pay_any_number_of_times,
        "When this creature enters, you may pay {1}{G} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then up to that many target lands you control become 3/3 Wolf creatures with haste that are still lands.",
    )],
    delayed: &[delayed_trigger(
        counters_then_animate,
        "When you pay this cost one or more times, put that many +1/+1 counters on this creature, then up to that many target lands you control become 3/3 Wolf creatures with haste that are still lands.",
    )
    .targets(&[targets::LAND_YOU_CONTROL.between(0, TargetSpec::COUNTED)])],
    ..oracle::PRIMAL_ADVERSARY
};
