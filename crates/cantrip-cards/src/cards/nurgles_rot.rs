use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers::ATTACHED_CREATURE_DIES_ABOUT_IT};
use cantrip_oracle as oracle;

/// "A 1/3 black Demon creature token named Plaguebearer of Nurgle" (CR 111.4: its name is given, not made of its subtypes).
static PLAGUEBEARER_OF_NURGLE: CardDef = CardDef {
    name: "Plaguebearer of Nurgle",
    has_cost: false,
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Demon]),
    power: Some(1),
    toughness: Some(3),
    ..CardDef::BLANK
};

/// "Return this card to its owner's hand and you create a 1/3 black Demon creature token named Plaguebearer of Nurgle."
/// (CR 400.7f, 608.2c): the card this Aura became as the enchanted creature left, returned only if it is still there; the token
/// is made either way. "You" is this Aura's controller.
fn return_and_create(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let this = g.found_aura_after_enchanted_left(item.object, creature);
    g.return_to_hand(&this);
    tokens::create(g, item.controller, &PLAGUEBEARER_OF_NURGLE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_AN_OPPONENT_CONTROLS),
    abilities: &[triggered(
        ATTACHED_CREATURE_DIES_ABOUT_IT,
        return_and_create,
        "When enchanted creature dies, return this card to its owner's hand and you create a 1/3 black Demon creature token named Plaguebearer of Nurgle.",
    )],
    ..oracle::NURGLES_ROT
};

pub static EXTRA: &[&CardDef] = &[&PLAGUEBEARER_OF_NURGLE];
