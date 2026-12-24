use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "A 2/2 red Dragon creature token with flying and '{R}: This token gets +1/+0 until end of turn.'" (CR 111.4, 702.9).
pub static DRAGON: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Flying]),
    abilities: &[ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This token gets +1/+0 until end of turn.")],
    text: "Flying\n{R}: This token gets +1/+0 until end of turn.",
    ..token!(Dragon)
};

/// "When this creature dies, create a 2/2 red Dragon creature token with flying": the controller it had as it died (CR 603.10a).
fn create_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DRAGON, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        create_a_dragon,
        "When this creature dies, create a 2/2 red Dragon creature token with flying and \"{R}: This token gets +1/+0 until end of turn.\"",
    )],
    ..oracle::DRAGON_EGG
};

pub static EXTRA: &[&CardDef] = &[&DRAGON];
