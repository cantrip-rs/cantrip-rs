use cantrip_api::*;
use cantrip_mechanics::{fight, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to target creature or planeswalker you don't control" (CR 120.3,
/// 609.7, 608.2b): the first target bites the second with its power as the spell resolves; if either is illegal then, nothing is
/// dealt. "You don't control" is what Bite Down prints too.
pub static THRASH: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS], fight::first_target_bites_second),
    ..oracle::THRASH
};

/// The 4/4 red and green Beast creature token with trample (CR 111.1, 702.19a) Threat makes.
static BEAST: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::Green).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Trample]),
    ..token!(Beast)
};

/// "Create a 4/4 red and green Beast creature token with trample." (CR 111.1): one Beast under the controller of the resolving spell.
fn create_a_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BEAST, 1)?;
    Ok(())
}

pub static THREAT: CardDef = CardDef { spell: spell(&[], create_a_beast), ..oracle::THREAT };

pub static CARD: CardDef = CardDef { split: Some((&THRASH, &THREAT)), ..oracle::THRASH_THREAT };

pub static EXTRA: &[&CardDef] = &[&THRASH, &THREAT, &BEAST];
