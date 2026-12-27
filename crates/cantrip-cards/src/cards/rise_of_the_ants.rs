use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, tokens};
use cantrip_oracle as oracle;

/// The 3/3 green Insect creature token (CR 111.4). Rise of the Ants makes two of them.
pub static INSECT_3_3: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Insect)
};

/// "Create two 3/3 green Insect creature tokens. You gain 2 life." (CR 111.1, 119.3)
fn two_insects_and_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &INSECT_3_3, 2)?;
    effects::gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], two_insects_and_gain_two),
    ways: &[flashback::way(cost("{6}{G}{G}"), "Flashback {6}{G}{G}")],
    ..oracle::RISE_OF_THE_ANTS
};

pub static EXTRA: &[&CardDef] = &[&INSECT_3_3];
