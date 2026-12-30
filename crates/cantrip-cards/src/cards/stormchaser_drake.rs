use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Flying is a core keyword. "Whenever this creature becomes the target of a spell you control" is the matcher Illuminator
/// Virtuoso shares (`triggers::targeted_by_a_spell_you_control`): a spell, not an ability, that its controller cast.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, triggers::targeted_by_a_spell_you_control),
        effects::draw_a_card,
        "Whenever this creature becomes the target of a spell you control, draw a card.",
    )],
    ..oracle::STORMCHASER_DRAKE
};
