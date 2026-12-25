use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::CREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "When you cast a creature spell, sacrifice this creature." A cast trigger (CR 603.2, 601.2i): it goes on the stack above
/// the creature spell, so the creature is sacrificed before that spell resolves. The creature's own casting does not count:
/// it is not on the battlefield while it is cast.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_SPELL_YOU_CAST,
        effects::sacrifice_self,
        "When you cast a creature spell, sacrifice this creature.",
    )],
    ..oracle::SKITTERING_MONSTROSITY
};
