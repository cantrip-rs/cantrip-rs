use cantrip_api::*;
use cantrip_mechanics::{target_player_sacrifices_a_creature, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Split second (CR 702.61a): while it is on the stack, players can't cast spells or activate abilities that aren't mana
    // abilities; the core enforces it.
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    // Target player sacrifices a creature of their choice (CR 701.21a): the player chooses among their creatures.
    spell: spell(&[targets::PLAYER], target_player_sacrifices_a_creature),
    ..oracle::SUDDEN_EDICT
};
