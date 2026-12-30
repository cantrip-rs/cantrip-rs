use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may cast Hero spells as though they had flash" (CR 601.3, 601.3b, 702.8a): its controller's, from whatever zone they cast
/// them from, judged as the spell would be on the stack under them (CR 601.3e). The Hero type is read through the words of this
/// card's text (CR 612).
fn hero_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(spell).has_subtype(q.words(asker.source).subtype(Subtype::Hero))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::draw_a_card, "When this enchantment enters, draw a card.")],
    flash_rules: &[hero_you_cast],
    ..oracle::BLUR_OF_HEROISM
};
