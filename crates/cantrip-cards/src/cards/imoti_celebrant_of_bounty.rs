use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "Spells you cast with mana value 6 or greater have cascade" (CR 601.2i, 702.85c, 202.3): a spell on the stack that was cast,
/// not a copy of one, by this permanent's controller, with a mana value of 6 or more as it is on the stack.
fn spell_you_cast_with_mana_value_6_or_greater(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    view.mana_value(affected, chars) >= 6 && statics::spell_you_cast(view, source, affected)
}

/// Imoti has cascade itself (CR 702.85a) and grants one instance of it to each spell its controller casts with mana value 6
/// or greater (CR 702.85c): each granted instance is its own ability and triggers when that spell is cast.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    delayed: &[triggers::CASCADE],
    statics: &[static_ability(
        Layer::Ability,
        spell_you_cast_with_mana_value_6_or_greater,
        statics::grant_delayed_ability,
        "Spells you cast with mana value 6 or greater have cascade.",
    )
    .everywhere()],
    ..oracle::IMOTI_CELEBRANT_OF_BOUNTY
};
