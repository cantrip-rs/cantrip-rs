use cantrip_api::*;
use cantrip_mechanics::each_player_keeps_one_of_each_type;
use cantrip_oracle as oracle;

/// "An artifact, a creature, an enchantment, and a land", the types in the order they are printed.
const KINDS: &[CardType] = &[CardType::Artifact, CardType::Creature, CardType::Enchantment, CardType::Land];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| each_player_keeps_one_of_each_type(g, item.object, KINDS, |_| true)),
    ..oracle::CATACLYSM
};
