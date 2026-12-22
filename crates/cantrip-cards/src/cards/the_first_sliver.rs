use cantrip_api::*;
use cantrip_mechanics::{lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Sliver spells you cast" (CR 601.2i, 707.10): a spell its controller cast, not a copy of one, that is a Sliver as it is on the stack,
/// the type read through the words of the source's text (CR 612.2).
fn sliver_spell_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    statics::spells_of_subtype::<{ lands::sub(Subtype::Sliver) }>(view, source, affected, chars) && statics::spell_you_cast(view, source, affected)
}

/// Cascade (CR 702.85), and "Sliver spells you cast have cascade." (CR 113.6): while this is on the battlefield, so it gives its own spell
/// no second instance.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    delayed: &[triggers::CASCADE],
    statics: &[static_ability(Layer::Ability, sliver_spell_you_cast, statics::grant_delayed_ability, "Sliver spells you cast have cascade.").everywhere()],
    ..oracle::THE_FIRST_SLIVER
};
