use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS, tribute};
use cantrip_oracle as oracle;

/// "It gets +1/+1 and gains haste until end of turn."
fn gets_bigger_and_gains_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets_and_gains(g, item, 1, 1, Keyword::Haste)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, gets_bigger_and_gains_haste, "When this creature enters, if tribute wasn't paid, it gets +1/+1 and gains haste until end of turn.")
        .condition(tribute::was_not_paid)],
    enters: Some(tribute::enters::<1>),
    labels: tribute::LABELS,
    ..oracle::FANATIC_OF_XENAGOS
};
