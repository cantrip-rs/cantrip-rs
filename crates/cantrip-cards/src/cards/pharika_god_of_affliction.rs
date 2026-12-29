use cantrip_api::*;
use cantrip_mechanics::{devotion, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 black and green Snake enchantment creature token with deathtouch (CR 111.4).
pub static SNAKE: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Black).0 | ColorSet::of(Color::Green).0)),
    types: TypeSet::of(&[CardType::Enchantment, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Deathtouch]),
    text: "Deathtouch",
    ..token!(Snake)
};

/// "Exile target creature card from a graveyard. Its owner creates a 1/1 black and green Snake enchantment creature token with
/// deathtouch." (CR 701.13, 111.4): the target, if it is still a legal target, is exiled, and its owner, whoever controls
/// Pharika, creates the token; nothing is created when the target is gone (CR 608.2b).
fn exile_it_and_its_owner_creates_a_snake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(card).owner;
    g.exile(card);
    g.end_sentence();
    tokens::create(g, owner, &SNAKE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ (1 << Color::Black as u8) | (1 << Color::Green as u8) }, 7>(
        "As long as your devotion to black and green is less than seven, Pharika isn't a creature.",
    )],
    abilities: &[ability(
        cost("{B}{G}"),
        exile_it_and_its_owner_creates_a_snake,
        "{B}{G}: Exile target creature card from a graveyard. Its owner creates a 1/1 black and green Snake enchantment creature token with deathtouch.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::PHARIKA_GOD_OF_AFFLICTION
};

pub static EXTRA: &[&CardDef] = &[&SNAKE];
