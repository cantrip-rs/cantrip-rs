use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, each opponent sacrifices a creature of their choice." (CR 603.2, 601.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::each_opponent_sacrifices_creatures::<1>,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, each opponent sacrifices a creature of their choice.",
    )],
    ..oracle::AGENT_OF_THE_FATES
};
