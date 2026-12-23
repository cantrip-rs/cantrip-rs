use cantrip_api::*;
use cantrip_mechanics::{each_player_keeps_one_of_each_type, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "An artifact, a creature, an enchantment, and a planeswalker", the types in the order they are printed.
const KINDS: &[CardType] = &[CardType::Artifact, CardType::Creature, CardType::Enchantment, CardType::Planeswalker];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| each_player_keeps_one_of_each_type(g, item.object, KINDS, |c| !c.is(CardType::Land)),
        "When this creature enters, each player chooses an artifact, a creature, an enchantment, and a planeswalker from among the nonland permanents they control, then sacrifices the rest.",
    )],
    ..oracle::CATACLYSMIC_GEARHULK
};
