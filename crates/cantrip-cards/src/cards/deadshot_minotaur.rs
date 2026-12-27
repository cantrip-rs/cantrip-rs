use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 3 damage to target creature with flying." (CR 603.3, 120.3): one target, chosen as the
/// trigger goes on the stack; nothing is dealt if that creature is no longer a legal target as the trigger resolves (CR 608.2b).
/// Cycling is CR 702.29a.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::damage_first_target::<3>,
            "When this creature enters, it deals 3 damage to target creature with flying.",
        )
        .targets(&[targets::CREATURE_WITH_FLYING]),
        triggers::cycling(mana("{R/G}"), "Cycling {R/G} ({R/G}, Discard this card: Draw a card.)"),
    ],
    ..oracle::DEADSHOT_MINOTAUR
};
