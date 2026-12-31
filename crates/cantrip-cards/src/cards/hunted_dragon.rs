use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 white Knight creature token with first strike that Hunted Dragon gives an opponent (CR 111.4, 702.7).
pub static KNIGHT_2_2_WHITE_FIRST_STRIKE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::FirstStrike]),
    text: "First strike",
    ..token!(Knight)
};

/// "When this creature enters, target opponent creates three 2/2 white Knight creature tokens with first strike." (CR 111.2, 608.2b):
/// the tokens are made under that opponent's control, together; nothing happens if the opponent is no longer a legal target.
fn target_opponent_creates_three_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, opponent, &KNIGHT_2_2_WHITE_FIRST_STRIKE, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, target_opponent_creates_three_knights, "When this creature enters, target opponent creates three 2/2 white Knight creature tokens with first strike.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::HUNTED_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&KNIGHT_2_2_WHITE_FIRST_STRIKE];
