use cantrip_api::*;
use cantrip_mechanics::{kicker, tokens, triggers};
use cantrip_oracle as oracle;

/// "Karox Bladewing, a legendary 4/4 red Dragon creature token with flying" (CR 111.4, 205.4a): Verix Bladewing is its only printed
/// maker, so it is defined here.
static KAROX_BLADEWING: CardDef = CardDef {
    name: "Karox Bladewing",
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Dragon]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..CardDef::BLANK
};

/// "When Verix Bladewing enters, if it was kicked, create Karox Bladewing" (CR 603.4, 702.33d).
fn create_karox_bladewing(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KAROX_BLADEWING, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&KAROX_BLADEWING];

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}")),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_karox_bladewing,
        "When Verix Bladewing enters, if it was kicked, create Karox Bladewing, a legendary 4/4 red Dragon creature token with flying.",
    )
    .condition(kicker::was_kicked)],
    ..oracle::VERIX_BLADEWING
};
