use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature becomes the target of a spell or ability, return this creature to its owner's hand." (CR 603.2, 115.1):
/// the trigger goes on the stack above the spell or ability that targeted it, so it resolves first and the targeting spell
/// or ability is left without this target. Its controller's own targeting counts, as does an opponent's.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY, effects::return_this_to_hand, "When this creature becomes the target of a spell or ability, return this creature to its owner's hand."),
    ],
    ..oracle::PETRAHYDROX
};
