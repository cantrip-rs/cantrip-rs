use cantrip_api::*;
use cantrip_mechanics::{effects, tempting_offer, tokens};
use cantrip_oracle as oracle;

/// A 1/1 red Elemental creature token with haste. Only this card makes it, so the definition stays here.
static ELEMENTAL_1_1_RED_HASTE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Elemental)
};

/// "Each opponent may create X 1/1 red Elemental creature tokens with haste."
const OFFER: Question = Question::new("CreateToken", "create that many 1/1 red Elemental creature tokens with haste?", "As many as X", "Create them", "Don't");

/// "Create X 1/1 red Elemental creature tokens with haste. Each opponent may create X 1/1 red Elemental creature tokens with
/// haste. For each opponent who does, create X 1/1 red Elemental creature tokens with haste." Once every opponent has decided,
/// the tokens of those who accepted are created together (ruling 2013-10-17); the controller then creates X once more for each
/// of them, one after another.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    tokens::create(g, you, &ELEMENTAL_1_1_RED_HASTE, item.x)?;
    let accepted = tempting_offer::accepting_opponents(g, you, |g, opponent| effects::ask_may(g, opponent, item.object, Purpose::Ask(&OFFER)))?;
    let elementals: Vec<Together> = accepted.iter().map(|&player| Together::CreateTokens { token: &ELEMENTAL_1_1_RED_HASTE, player, count: item.x }).collect();
    g.together(&elementals);
    for _ in &accepted {
        tokens::create(g, you, &ELEMENTAL_1_1_RED_HASTE, item.x)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TEMPT_WITH_VENGEANCE };

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_1_1_RED_HASTE];
