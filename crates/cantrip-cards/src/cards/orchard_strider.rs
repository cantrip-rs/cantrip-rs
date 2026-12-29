use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS, typecycling};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

/// "Create two Food tokens" (CR 111.1, 111.10b): made together, as one event.
fn two_foods(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FOOD, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, two_foods, "When this creature enters, create two Food tokens. (They're artifacts with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        typecycling::basic_landcycling(mana("{1}{G}"), "Basic landcycling {1}{G}"),
    ],
    ..oracle::ORCHARD_STRIDER
};
