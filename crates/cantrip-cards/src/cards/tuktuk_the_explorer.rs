use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// Tuktuk the Returned, the legendary 5/5 colorless Goblin Golem artifact creature token (CR 111.4). Its name isn't Tuktuk the
/// Explorer's, so the legend rule leaves one of each alone (CR 704.5j).
pub static TUKTUK_THE_RETURNED: CardDef = CardDef {
    name: "Tuktuk the Returned",
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Goblin, Subtype::Golem]),
    supertypes: Supertypes { legendary: true, basic: false, snow: false, world: false },
    colors: Some(ColorSet::NONE),
    has_cost: false,
    power: Some(5),
    toughness: Some(5),
    ..CardDef::BLANK
};

/// "Create Tuktuk the Returned" (CR 111.1), for the player who controlled Tuktuk the Explorer as it died.
fn create_tuktuk_the_returned(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &TUKTUK_THE_RETURNED, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        create_tuktuk_the_returned,
        "When Tuktuk the Explorer dies, create Tuktuk the Returned, a legendary 5/5 colorless Goblin Golem artifact creature token.",
    )],
    ..oracle::TUKTUK_THE_EXPLORER
};

pub static EXTRA: &[&CardDef] = &[&TUKTUK_THE_RETURNED];
