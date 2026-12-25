use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Jedit Ojanen attacks or blocks, create a 2/2 green Cat Warrior creature token with forestwalk." (CR 603.1, 111.4).
/// The token is made under the controller of the ability. It is not attacking or blocking.
fn create_a_cat_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CAT_WARRIOR, 1).map(|_| ())
}

/// A 2/2 green Cat Warrior creature token with forestwalk (CR 111, 702.14). Only Jedit Ojanen makes this token, so it is written
/// here rather than on the shared token list.
pub static CAT_WARRIOR: CardDef = CardDef {
    has_cost: false,
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Forestwalk]),
    ..token!(Cat Warrior)
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_OR_BLOCKS,
        create_a_cat_warrior,
        "Whenever Jedit Ojanen attacks or blocks, create a 2/2 green Cat Warrior creature token with forestwalk.",
    )],
    ..oracle::JEDIT_OJANEN_OF_EFRAVA
};

pub static EXTRA: &[&CardDef] = &[&CAT_WARRIOR];
