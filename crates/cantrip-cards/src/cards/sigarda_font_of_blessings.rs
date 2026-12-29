use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Angel spells and Human spells" (CR 205.3m, 612.2): the card on top of the library as the spell it would be, a
/// double-faced card by the face cast, the creature types read through the words of this text. A land is never cast (CR 305.1).
fn angel_or_human_spell(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    let words = q.words(asker.source);
    let chars = q.chars(card);
    chars.has_subtype(words.subtype(Subtype::Angel)) || chars.has_subtype(words.subtype(Subtype::Human))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::other_permanents_you_control, statics::have_hexproof, "Other permanents you control have hexproof.")],
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(angel_or_human_spell, None)],
    ..oracle::SIGARDA_FONT_OF_BLESSINGS
};
