//! Prowl [cost] (CR 702.76a): "You may pay [cost] rather than pay this spell's mana cost if a player was dealt combat damage
//! this turn by a source that, at the time it dealt that damage, was under your control and had any of this spell's creature
//! types." Latchkey Faerie, Thieves' Fortune and Morsel Theft print it; Hunting Velociraptor gives it to Dinosaur spells
//! (`granted`).
//!
//! A card with prowl lists `way(cost, text)` among its `ways`: an alternative cost (CR 118.9) paid following CR 601.2b and
//! 601.2f-h. The condition is asked of the history: each combat damage dealt to a player this turn, with its source as it was
//! when it dealt it (`history::DamageDealt::chars`) and its controller then, whatever happened to either since. The spell's
//! creature types are the card's as it is now, a changeling's being all of them; the creature types of a noncreature card are
//! its Kindred ones (CR 308.1).
//!
//! ```ignore
//! ways: &[prowl::way(mana("{2}{U}"), "Prowl {2}{U}")],
//! ```

use cantrip_api::*;

/// Whether a player was dealt combat damage this turn by a source its asker then controlled that then had a creature type of
/// the asking spell's (CR 702.76a).
pub fn your_source_of_its_type_dealt_combat_damage(q: &dyn Query, asker: &Asker) -> bool {
    a_source_of_its_type_dealt_combat_damage(q, asker.controller, asker.source)
}

/// `your_source_of_its_type_dealt_combat_damage` of `spell`, about to be cast by `player`: what a permanent that gives spells
/// prowl asks (`granted`).
pub fn a_source_of_its_type_dealt_combat_damage(q: &dyn Query, player: PlayerId, spell: ObjectId) -> bool {
    let types = q.chars(spell).subtypes;
    q.history().damage_dealt().any(|d| {
        d.combat
            && matches!(d.target, Target::Player(_))
            && d.controller == player
            && crate::statics::shares_creature_type(d.chars(q).subtypes, types)
    })
}

/// Prowl a permanent gives to spells (CR 702.76a, 604): "Dinosaur spells you cast have prowl {2}{R}" (Hunting Velociraptor).
/// `applies` says which spells have it, whether or not its cost may be paid now, which the keyword asks of them itself (its
/// `condition`); `mana` is its cost and `text` what the menu calls it. It is an alternative cost offered wherever the spell may
/// be cast from (CR 118.9).
pub const fn granted(applies: fn(&dyn Query, &Asker, ObjectId, PlayerId) -> bool, mana: ManaCost, text: &'static str) -> SpellAlternative {
    SpellAlternative { text, applies, condition: Some(may_prowl), cost: InsteadOfManaCost::Mana(mana), kind: WayKind::Prowl, ..SpellAlternative::PLAIN }
}

fn may_prowl(q: &dyn Query, _: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    a_source_of_its_type_dealt_combat_damage(q, player, spell)
}

/// The alternative cost of prowl: `cost` rather than the mana cost (CR 118.9). `text` is the keyword as printed ("Prowl
/// {2}{U}").
pub const fn way(cost: ManaCost, text: &'static str) -> WayDef {
    cantrip_api::way(Cost::mana(cost), ZoneKind::Hand, text).condition(your_source_of_its_type_dealt_combat_damage).kind(WayKind::Prowl)
}

/// "If this spell's prowl cost was paid" of the spell or of the permanent it became: its own prowl cost, or the one a permanent
/// gave it (`granted`), which is a prowl cost as much as the printed one (CR 702.76a). A copy of the spell had it paid too (CR
/// 707.10). Morsel Theft and Notorious Throng ask it as they resolve.
pub fn paid(q: &dyn Query, id: ObjectId) -> bool {
    crate::sneak::cast_through_turn(q, id, WayKind::Prowl).is_some()
}

/// "When this creature enters, if its prowl cost was paid" (CR 603.4) as an ability's condition. Latchkey Faerie and Earwig
/// Squad print it.
pub fn its_cost_was_paid(q: &dyn Query, asker: &Asker) -> bool {
    paid(q, asker.source)
}
