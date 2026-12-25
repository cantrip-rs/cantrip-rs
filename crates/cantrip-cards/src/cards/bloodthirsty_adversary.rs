use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "PayAnyNumberOfTimes",
    "pay {2}{R} any number of times?",
    "When you do, put that many +1/+1 counters on it, then exile up to that many target instant and/or sorcery cards from your graveyard and copy them",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "You may pay {2}{R} any number of times. When you pay this cost one or more times, ..." (CR 118.12, 603.12a): one payment whose number
/// of times is chosen as it is paid, and one reflexive ability that counts them.
fn pay_any_number_of_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let paid = g.may_pay_times(g.item_asker(item, you), item.object, mana("{2}{R}"), ANY_NUMBER_OF_TIMES, &PAY)?;
    if paid > 0 {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(this, 0), Target::None, paid);
    }
    Ok(())
}

/// "Put that many +1/+1 counters on this creature, then exile [the targets] and copy them. You may cast any number of the copies without
/// paying their mana costs" (CR 608.2c, 707.12, 608.2g): that many counters whatever number of targets was chosen, the cards still
/// legal exiled together, and a copy of each made in exile, to be cast now or not at all. The cards themselves stay in exile.
fn counters_then_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::x_plus_one_counters_on_this(g, item)?;
    g.end_sentence();
    let cards = targets::legal_objects(g, item);
    let exiled = g.exile_all(&cards);
    let copies: Vec<ObjectId> = exiled.into_iter().filter_map(|card| g.create_copy_in_exile(card, item.controller)).collect();
    choose::cast_any_number_free(g, item.controller, item.object, &copies)
}

/// Haste is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        pay_any_number_of_times,
        "When this creature enters, you may pay {2}{R} any number of times. When you pay this cost one or more times, put that many +1/+1 counters on this creature, then exile up to that many target instant and/or sorcery cards with mana value 3 or less from your graveyard and copy them. You may cast any number of the copies without paying their mana costs.",
    )],
    delayed: &[delayed_trigger(
        counters_then_copies,
        "When you pay this cost one or more times, put that many +1/+1 counters on this creature, then exile up to that many target instant and/or sorcery cards with mana value 3 or less from your graveyard and copy them. You may cast any number of the copies without paying their mana costs.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD.between(0, TargetSpec::COUNTED)])],
    ..oracle::BLOODTHIRSTY_ADVERSARY
};
