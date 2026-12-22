use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The colorless Shapeshifter creature token with changeling and deathtouch that Formless Genesis makes, sized by it.
pub static SHAPESHIFTER_DEATHTOUCH: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Creature]),
    keywords: Keywords::of(&[Keyword::Changeling, Keyword::Deathtouch]),
    text: "Changeling (This creature is every creature type.)\nDeathtouch",
    ..token!(Shapeshifter)
};

/// "Create an X/X colorless Shapeshifter creature token with changeling and deathtouch, where X is the number of land cards in
/// your graveyard" (CR 111.1, 608.2h, 702.73a). X is counted as the spell resolves, so a land discarded to pay for retrace is
/// already in the graveyard then.
fn create_shapeshifter_sized_to_lands_in_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = g.graveyard_of(item.controller).iter().filter(|&&id| g.chars(id).is(CardType::Land)).count() as i32;
    tokens::create_sized(g, item.object, item.controller, &SHAPESHIFTER_DEATHTOUCH, (lands, lands), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Changeling, Keyword::Retrace]),
    spell: spell(&[], create_shapeshifter_sized_to_lands_in_graveyard),
    ..oracle::FORMLESS_GENESIS
};

pub static EXTRA: &[&CardDef] = &[&SHAPESHIFTER_DEATHTOUCH];
