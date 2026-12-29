use cantrip_api::*;
use cantrip_mechanics::{tokens, training, triggers};
use cantrip_oracle as oracle;

/// The 1/1 green and white Human Soldier creature token with training (CR 111.4, 702.149a). Only Torens makes it.
static HUMAN_SOLDIER_WITH_TRAINING: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[training::TRIGGER],
    text: "Training",
    ..token!(Human Soldier)
};

/// "Create a 1/1 green and white Human Soldier creature token with training." (CR 111.1, 701.7a)
fn create_a_trainee(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &HUMAN_SOLDIER_WITH_TRAINING, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        training::TRIGGER,
        triggered(
            triggers::CREATURE_SPELL_YOU_CAST,
            create_a_trainee,
            "Whenever you cast a creature spell, create a 1/1 green and white Human Soldier creature token with training.",
        ),
    ],
    ..oracle::TORENS_FIST_OF_THE_ANGELS
};

pub static EXTRA: &[&CardDef] = &[&HUMAN_SOLDIER_WITH_TRAINING];
