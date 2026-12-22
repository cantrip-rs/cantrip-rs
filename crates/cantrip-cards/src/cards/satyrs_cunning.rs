use cantrip_api::*;
use cantrip_mechanics::{escape, tokens};
use cantrip_oracle as oracle;

/// The 1/1 red Satyr creature token with "This token can't block." (CR 111.1, 509.1b), worded as this card's token rule words it.
static SATYR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::CantBlock]),
    text: "This token can't block.",
    ..token!(Satyr)
};

/// "Create a 1/1 red Satyr creature token with \"This token can't block.\"" (CR 111.1, 608.2c): one token made for its
/// controller as the spell resolves; no target, so it resolves whatever the board is (CR 608.2b does not apply).
fn create_satyr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SATYR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef { targets: &[], effect: create_satyr }),
    ways: &[escape::way(mana("{2}{R}"), 2, "Escape—{2}{R}, Exile two other cards from your graveyard")],
    ..oracle::SATYRS_CUNNING
};

pub static EXTRA: &[&CardDef] = &[&SATYR];
