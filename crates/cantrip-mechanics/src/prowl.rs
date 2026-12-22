//! Prowl [cost] (CR 702.76a): "You may pay [cost] rather than pay this spell's mana cost if a player was dealt combat damage
//! this turn by a source that, at the time it dealt that damage, was under your control and had any of this spell's creature
//! types." Latchkey Faerie, Thieves' Fortune and Morsel Theft print it.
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
    let types = q.chars(asker.source).subtypes;
    q.history().damage_dealt().any(|d| {
        d.combat
            && matches!(d.target, Target::Player(_))
            && d.controller == asker.controller
            && crate::statics::shares_creature_type(d.chars(q).subtypes, types)
    })
}

/// The alternative cost of prowl: `cost` rather than the mana cost (CR 118.9). `text` is the keyword as printed ("Prowl
/// {2}{U}").
pub const fn way(cost: ManaCost, text: &'static str) -> WayDef {
    cantrip_api::way(Cost::mana(cost), ZoneKind::Hand, text).condition(your_source_of_its_type_dealt_combat_damage).kind(WayKind::Prowl)
}

/// "If this spell's prowl cost was paid" of the spell or of the permanent it became: a copy of the spell had it paid too (CR
/// 707.10). Morsel Theft and Notorious Throng ask it as they resolve.
pub fn paid(q: &dyn Query, id: ObjectId) -> bool {
    crate::history::cast_by_own_way(q.card_table(), q.obj(id), WayKind::Prowl)
}

/// "When this creature enters, if its prowl cost was paid" (CR 603.4) as an ability's condition. Latchkey Faerie and Earwig
/// Squad print it.
pub fn its_cost_was_paid(q: &dyn Query, asker: &Asker) -> bool {
    paid(q, asker.source)
}
