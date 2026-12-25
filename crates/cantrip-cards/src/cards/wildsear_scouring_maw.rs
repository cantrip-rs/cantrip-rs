use cantrip_api::*;
use cantrip_mechanics::{obj_cast_from_your_hand, statics, triggers};
use cantrip_oracle as oracle;

/// "Enchantment spells you cast from your hand" (CR 601.2i, 707.10, 109.5): a spell on the stack that was cast, not a copy of one,
/// by this permanent's controller from their own hand, that is an enchantment as it is on the stack.
fn enchantment_spell_you_cast_from_your_hand(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    let s = view.state();
    chars.is(CardType::Enchantment)
        && obj_cast_from_your_hand(s.obj(affected), s.obj(source).controller)
        && statics::spell_you_cast(view, source, affected)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggers::CASCADE],
    statics: &[static_ability(
        Layer::Ability,
        enchantment_spell_you_cast_from_your_hand,
        statics::grant_delayed_ability,
        "Enchantment spells you cast from your hand have cascade.",
    )
    .everywhere()],
    ..oracle::WILDSEAR_SCOURING_MAW
};
