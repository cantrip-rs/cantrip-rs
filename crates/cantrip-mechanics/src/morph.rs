//! Morph [cost] (CR 702.37a): "You may cast this card as a 2/2 face-down creature with no text, no name, no subtypes, and
//! no mana cost by paying {3} rather than paying its mana cost", and turn it face up any time you have priority by paying
//! its morph cost (CR 702.37e). Zombie Cutthroat ("Morph—Pay 5 life"), Putrid Raptor ("Morph—Discard a Zombie card") and
//! Raven Guild Initiate ("Morph—Return a Bird you control to its owner's hand") print it.
//!
//! A card with morph lists `way(cost, text)` among its `ways`, `cost` its morph cost (mana, or any other cost: CR 118.1),
//! `text` the printed keyword line. Casting it face down and turning it face up are the rules' (CR 708, 116.2b): the way
//! casts the card as `intrinsic::MORPHED` for {3} (`cantrip_api::face_down_way`), and any face-down permanent that would have
//! morph if it were face up - cast face down, manifested or cloaked (CR 701.40c, 701.58c) - may be turned face up for this
//! cost as a special action (`intrinsic::TURN_UP_MORPH_TEXT`).
//!
//! ```ignore
//! ways: &[morph::way(Cost::mana(mana("{4}{W}")), "Morph {4}{W}")],
//! ways: &[morph::way(Cost::pay_life(5), "Morph\u{2014}Pay 5 life.")],
//! ```

use cantrip_api::*;

/// Morph `cost`: cast face down for {3} from wherever the card could be cast (CR 702.37c), turned face up for `cost`
/// (CR 702.37e). `text` is the keyword as printed ("Morph {4}{W}").
pub const fn way(cost: Cost, text: &'static str) -> WayDef {
    face_down_way(WayKind::Morph, cost, text)
}

/// "[A] creature with a morph ability" (CR 702.37, 109.2): a creature on the battlefield that has morph now. Megamorph is a morph
/// ability too (CR 702.37b); a face-down permanent has no abilities (CR 708.2), and one that lost its abilities has none either.
/// Master of the Veil and Weaver of Lies print it.
pub fn creature_with_a_morph_ability(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if crate::targets::is_a_creature(q, t) && q.chars(id).keywords.has(Keyword::Morph))
}

/// "Turn [these] face down" by an effect that lists no characteristics (CR 708.2a): together, each a nameless 2/2 creature that is
/// the same object it was, and can be turned up again for its morph cost (CR 702.37e). Nothing happens to one that has left the
/// battlefield, is face down already (CR 708.2b) or is double-faced (CR 712.13). Master of the Veil, Weaver of Lies, Mischievous
/// Quanar and Skittish Valesk print it.
pub fn turn_face_down(g: &mut dyn Game, permanents: &[ObjectId]) {
    let values = g.card_id(&intrinsic::MORPHED);
    g.turn_face_down(permanents, values);
}

/// "Turn this creature face down": `turn_face_down` of the ability's source. Mischievous Quanar and Skittish Valesk print it.
pub fn turn_this_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    turn_face_down(g, &[item.object]);
    Ok(())
}

/// X in "when this creature is turned face up", for `AbilityDef::counted_by`: the X chosen as its morph cost was paid (CR 107.3d,
/// 702.37f), 0 if an effect turned it face up. Read as the ability is put on the stack, `StackItem::counted` as it resolves.
/// Bane of the Living and Warbreak Trumpeter print it.
pub fn x_paid_to_turn_it_up(q: &dyn Query, asker: &Asker) -> u32 {
    q.obj(asker.source).x.max(0) as u32
}
