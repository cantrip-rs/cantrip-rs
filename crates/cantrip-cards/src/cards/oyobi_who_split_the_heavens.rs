use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a Spirit or Arcane spell, create a 3/3 white Spirit creature token with flying" (CR 111.4). Each such spell
/// makes its own token, so two Spirit spells cast together make two.
fn create_a_3_3_flying_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SPIRIT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
        create_a_3_3_flying_spirit,
        "Whenever you cast a Spirit or Arcane spell, create a 3/3 white Spirit creature token with flying.",
    )],
    ..oracle::OYOBI_WHO_SPLIT_THE_HEAVENS
};

static SPIRIT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Spirit)
};

pub static EXTRA: &[&CardDef] = &[&SPIRIT];
