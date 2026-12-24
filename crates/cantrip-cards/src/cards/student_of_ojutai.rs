use cantrip_api::*;
use cantrip_mechanics::{effects::gain_life_amount, triggers::NONCREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, you gain 2 life" (CR 603.2, 119.3): each noncreature spell its controller casts,
/// including an artifact or enchantment spell and a spell on an Adventure side. A creature spell does not set it off.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        NONCREATURE_SPELL_YOU_CAST,
        gain_life_amount::<2>,
        "Whenever you cast a noncreature spell, you gain 2 life.",
    )],
    ..oracle::STUDENT_OF_OJUTAI
};
