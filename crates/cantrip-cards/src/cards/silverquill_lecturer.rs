use cantrip_api::*;
use cantrip_mechanics::{demonstrate, statics};
use cantrip_oracle as oracle;

/// "Creature spells you cast" (CR 601.2i, 707.10), judged as they are on the stack.
fn creature_spell_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature) && statics::spell_you_cast(view, source, affected)
}

pub static CARD: CardDef = CardDef {
    delayed: &[demonstrate::trigger("Demonstrate (Whenever you cast a creature spell, you may copy it. If you do, choose an opponent to also copy it. Each copy becomes a token.)")],
    statics: &[static_ability(Layer::Ability, creature_spell_you_cast, statics::grant_delayed_ability, "Creature spells you cast have demonstrate.").everywhere()],
    ..oracle::SILVERQUILL_LECTURER
};
