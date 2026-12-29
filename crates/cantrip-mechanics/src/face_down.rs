//! Face-down spells and permanents (CR 708): what several effects make a permanent while it is face down, and the test for a
//! face-down creature spell.

use cantrip_api::*;

/// "It's a 2/2 Cyberman artifact creature": what a permanent turned face down, or put onto the battlefield face down, by an effect
/// with these words is while it is face down (CR 708.2a). It has no name, mana cost or text, and the values are its copiable ones (CR
/// 707.2); a card with morph or disguise may still be turned face up for that cost (CR 702.37e, 702.168d). Listed in the `EXTRA` of
/// Cyber Conversion, Cybership and The Cyber-Controller, which print it.
pub static CYBERMAN: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Cyberman]),
    ..intrinsic::BARE
};

/// Whether a spell being cast is a face-down creature spell (CR 708.2a, 708.4): what it is face down, and not the card underneath. A
/// permanent on the battlefield is asked with `Obj::face_down`, an object about to enter with `creature_entering`. Dream Chisel,
/// Kadena, Slinking Sorcerer and Panoptic Projektor ask it.
pub fn creature(q: &dyn Query, id: ObjectId) -> bool {
    is_face_down_creature(q, &q.chars(id))
}

/// Whether `entering`, an object about to enter the battlefield, will be a face-down creature there (CR 708.3, 614.12): one turned face
/// down before it enters, whatever puts it there. A Clone entering as a copy of a face-down creature, or a token made as one, has
/// that creature's face-down values and is face up (CR 707.2). Veiled Ascension asks it.
pub fn creature_entering(q: &dyn Query, entering: ObjectId) -> bool {
    turned_face_down(q.card_table(), q.obj(entering)).is_some() && q.chars(entering).is(CardType::Creature)
}

fn is_face_down_creature(q: &dyn Query, chars: &Chars) -> bool {
    q.card(chars.card).face_down && chars.is(CardType::Creature)
}

/// Whether `spell` is the first face-down creature spell `player` casts this turn (CR 601.2f): no other was cast by them this turn,
/// before the asking permanent came to the battlefield included. Kadena, Slinking Sorcerer asks it.
pub fn first_creature_spell_you_cast_this_turn(q: &dyn Query, spell: ObjectId, player: PlayerId) -> bool {
    creature(q, spell) && !q.history().casts_by(player).any(|c| c.spell != spell && is_face_down_creature(q, &c.chars(q)))
}

/// The number of face-down creatures on the battlefield, whoever controls them (CR 708.2a), read through the layers before the one being
/// applied. A face-up copy of a face-down creature has its values but is not face down (CR 707.2). Ixidron and Primal Whisperer count them.
pub fn creatures_on_the_battlefield_in_layers(q: &dyn LayerQuery) -> i32 {
    q.state().battlefield().iter().filter(|&&id| q.state().obj(id).face_down && q.chars(id).is(CardType::Creature)).count() as i32
}
