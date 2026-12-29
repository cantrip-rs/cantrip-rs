use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes the target of a spell or ability, mill two cards." (CR 603.2, 701.17a): its controller mills two
/// cards, whoever controls the spell or ability that targeted it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY, effects::you_mill::<2>,
        "Whenever this creature becomes the target of a spell or ability, mill two cards.")],
    ..oracle::CEPHALID_ARISTOCRAT
};
