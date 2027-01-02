use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 1/1 green Elf Druid creature token named Llanowar Elves that Llanowar Mentor makes (CR 111.4). The text names it, so the name
/// does not come from its subtypes; unlike the card of that name it has no mana cost (ruling 2021-03-19).
pub static LLANOWAR_ELVES_TOKEN: CardDef = CardDef {
    name: "Llanowar Elves",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Elf, Subtype::Druid]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    ..CardDef::BLANK
};

/// "Create a 1/1 green Elf Druid creature token named Llanowar Elves. It has "{T}: Add {G}."" (CR 111.1).
fn create_llanowar_elves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &LLANOWAR_ELVES_TOKEN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(TAP).and(discard_cards(1)),
        create_llanowar_elves,
        "{G}, {T}, Discard a card: Create a 1/1 green Elf Druid creature token named Llanowar Elves. It has \"{T}: Add {G}.\"",
    )],
    ..oracle::LLANOWAR_MENTOR
};

pub static EXTRA: &[&CardDef] = &[&LLANOWAR_ELVES_TOKEN];
