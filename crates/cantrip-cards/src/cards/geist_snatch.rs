use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 blue Spirit creature token with flying that Geist Snatch makes (CR 111.4).
pub static SPIRIT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Spirit)
};

pub static EXTRA: &[&CardDef] = &[&SPIRIT];

/// "Counter target creature spell. Create a 1/1 blue Spirit creature token with flying." (CR 701.6a, 111.2): you get the token, also
/// when the spell can't be countered (the ruling); with its one target gone the spell doesn't resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    tokens::create(g, item.controller, &SPIRIT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_SPELL], effect), ..oracle::GEIST_SNATCH };
