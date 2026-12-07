use cantrip_api::*;
use cantrip_mechanics::{obj_cast_from_your_hand, statics, triggers};
use cantrip_oracle as oracle;

/// "Colorless spells you cast from your hand with mana value 7 or greater" (CR 601.2i, 707.10, 109.5, 202.3): a spell on the
/// stack that was cast, not a copy of one, by this permanent's controller from their own hand, that is colorless (CR 105.2c)
/// with a mana value of 7 or more, both as it is on the stack.
fn colorless_mana_value_7_spell_you_cast_from_your_hand(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    let s = view.state();
    chars.colors.is_empty()
        && view.mana_value(affected, chars) >= 7
        && obj_cast_from_your_hand(s.obj(affected), s.obj(source).controller)
        && statics::spell_you_cast(view, source, affected)
}

/// "Cascade, cascade." (CR 702.85a, 702.85c): two instances of cascade, each its own ability granted to the spell and each
/// triggering separately when it is cast. One grant gives one instance, so the static ability is printed twice.
pub static CARD: CardDef = CardDef {
    delayed: &[triggers::CASCADE],
    statics: &[
        static_ability(
            Layer::Ability,
            colorless_mana_value_7_spell_you_cast_from_your_hand,
            statics::grant_delayed_ability,
            "Colorless spells you cast from your hand with mana value 7 or greater have cascade.",
        )
        .everywhere(),
        static_ability(
            Layer::Ability,
            colorless_mana_value_7_spell_you_cast_from_your_hand,
            statics::grant_delayed_ability,
            "Colorless spells you cast from your hand with mana value 7 or greater have cascade.",
        )
        .everywhere(),
    ],
    ..oracle::ZHULODOK_VOID_GORGER
};
