use cantrip_api::pay::{chosen, PayRule};
use cantrip_api::*;
use cantrip_mechanics::targets::filters::creature;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Remove any number of +1/+1 counters from among creatures you control" (CR 118.3, 122.1): `chosen::REMOVE_COUNTERS_AMONG` of the one
/// kind, with X its number, announced up to the +1/+1 counters there are on those creatures.
static REMOVE_PLUS_ONE_COUNTERS: PayRule = PayRule {
    most: Some(|q, _, creatures| u32::try_from(creatures.iter().map(|&id| q.obj(id).counters(CounterKind::PlusOne).max(0)).sum::<i32>()).ok()),
    governs: "the number of +1/+1 counters you remove",
    ..chosen::REMOVE_COUNTERS_AMONG
};

/// "Frenzied Metabolism - ... This spell costs {2} less to cast for each counter removed this way" (CR 601.2b, 601.2f, 118.7a): how many
/// is announced, the total cost determined with it - never less than {G}{G} - and which counters come off chosen as it is paid.
const FRENZIED_METABOLISM: Cost = {
    let any_number = pay::PayPart { x: true, kind: Some(CounterKind::PlusOne), filter: Some(creature), ..pay::PayPart::new(&REMOVE_PLUS_ONE_COUNTERS, 0) };
    Cost { parts: pay::PayParts::of(any_number), ..Cost::NONE }.less_for_each(2)
};

pub static CARD: CardDef = CardDef {
    additional_cost: Some(FRENZIED_METABOLISM),
    // Reach and vigilance, and "Titanic - This creature can't be blocked by creatures with power 2 or less" (CR 509.1b).
    keywords: Keywords::of(&[Keyword::Reach, Keyword::Vigilance, Keyword::CantBeBlockedByPowerTwoOrLess]),
    abilities: &[triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    ..oracle::HIEROPHANT_BIO_TITAN
};
