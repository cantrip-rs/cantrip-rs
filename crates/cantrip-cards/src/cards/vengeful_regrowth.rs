use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets, tokens};
use cantrip_oracle as oracle;

/// The 4/2 green Plant Warrior creature token with reach (CR 111.3).
static PLANT_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Reach]),
    ..token!(Plant Warrior)
};

/// "Return up to three target land cards from your graveyard to the battlefield tapped. Create that many 4/2 green Plant Warrior
/// creature tokens with reach" (CR 110.5b, 111.1): the lands still legal as it resolves (CR 608.2b) enter tapped under their owners'
/// control (CR 110.2a), a card in your graveyard is your own, and one token is made for each land that entered.
fn return_lands_and_create_plant_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let returned = effects::return_targets_to_battlefield_tapped_under_their_owners(g, item)?;
    tokens::create(g, item.controller, &PLANT_WARRIOR, returned.len() as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD.between(0, 3)], return_lands_and_create_plant_warriors),
    ways: &[flashback::way(cost("{6}{G}{G}"), "Flashback {6}{G}{G}")],
    ..oracle::VENGEFUL_REGROWTH
};

pub static EXTRA: &[&CardDef] = &[&PLANT_WARRIOR];
