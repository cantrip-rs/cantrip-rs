use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// The 3/1 red Beast creature token named Carnivore (CR 111.4), made by Tooth and Claw alone.
pub static CARNIVORE: CardDef = CardDef {
    name: "Carnivore",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Beast]),
    power: Some(3),
    toughness: Some(1),
    ..CardDef::BLANK
};

/// "Create a 3/1 red Beast creature token named Carnivore." (CR 111.1): one made under the ability's controller as it resolves.
fn create_carnivore(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CARNIVORE, 1)?;
    Ok(())
}

/// "Sacrifice two creatures: ..." (CR 118.3): two creatures its controller chooses as the cost is paid, any of them the source.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(2, targets::filters::creature),
        create_carnivore,
        "Sacrifice two creatures: Create a 3/1 red Beast creature token named Carnivore.",
    )],
    ..oracle::TOOTH_AND_CLAW
};

pub static EXTRA: &[&CardDef] = &[&CARNIVORE];
