//! Freerunning [cost] (CR 702.173a): "You may pay [cost] rather than pay this spell's mana cost if a player was dealt combat
//! damage this turn by a creature that, at the time it dealt that damage, was an Assassin creature or a commander under
//! your control." Brotherhood Ambushers prints it.
//!
//! A card with freerunning lists `way(cost, text)` among its `ways`: an alternative cost (CR 118.9) paid following CR 601.2b
//! and 601.2f-h. The condition is asked of the history: each combat damage dealt to a player this turn with its source as it
//! was when it dealt it (`history::DamageDealt::chars`, the last-known row the damage event names) and its controller then -
//! "it doesn't matter what happens to that Assassin or commander after that" (the ruling). A commander is one by its
//! designation (CR 903.3, `history::DamageDealt::by_commander`), whoever owns it: only who controlled it is asked.
//!
//! A permanent that gives freerunning to spells (Ezio Auditore da Firenze) lists `granted` among its
//! `spell_alternatives`, whose cost asks the same condition.
//!
//! ```ignore
//! ways: &[freerunning::way(mana("{3}{B}"), "Freerunning {3}{B}")],
//! ```

use cantrip_api::*;

/// Whether a player was dealt combat damage this turn by a creature that was then an Assassin creature or a commander its asker
/// controlled (CR 702.173a).
pub fn assassin_or_commander_dealt_combat_damage(q: &dyn Query, asker: &Asker) -> bool {
    q.history().damage_dealt().any(|d| {
        d.combat && matches!(d.target, Target::Player(_)) && d.controller == asker.controller && {
            let then = d.chars(q);
            then.is(CardType::Creature) && (then.has_subtype(Subtype::Assassin) || d.by_commander(q))
        }
    })
}

/// The alternative cost of freerunning: `cost` rather than the mana cost (CR 118.9), if an Assassin creature or a commander
/// you controlled dealt combat damage to a player this turn. `text` is the keyword as printed ("Freerunning {3}{B}").
pub const fn way(cost: ManaCost, text: &'static str) -> WayDef {
    way_with_cost(Cost::mana(cost), text)
}

/// `way` for a freerunning cost that is not mana: Escape Detection's "Freerunning—Return a blue creature you control to its
/// owner's hand".
pub const fn way_with_cost(cost: Cost, text: &'static str) -> WayDef {
    cantrip_api::way(cost, ZoneKind::Hand, text).condition(assassin_or_commander_dealt_combat_damage).kind(WayKind::Freerunning)
}

/// Freerunning a permanent gives to spells (CR 702.173a, 604): "Assassin spells you cast have freerunning {B}{B}" (Ezio Auditore da
/// Firenze). `applies` says which spells have it, whether or not its cost may be paid now, which the keyword asks itself (its
/// `condition`); `mana` is its cost and `text` what the menu calls it.
pub const fn granted(applies: fn(&dyn Query, &Asker, ObjectId, PlayerId) -> bool, mana: ManaCost, text: &'static str) -> SpellAlternative {
    SpellAlternative { text, applies, condition: Some(may_freerun), cost: InsteadOfManaCost::Mana(mana), kind: WayKind::Freerunning, ..SpellAlternative::PLAIN }
}

fn may_freerun(q: &dyn Query, asker: &Asker, _: ObjectId, _: PlayerId) -> bool {
    assassin_or_commander_dealt_combat_damage(q, asker)
}

/// "A card with freerunning" (CR 702.173a): the card has the keyword itself (`has_way_of_its_own`), whether or not its cost
/// could be paid. Jacob Frye asks it of a card in a graveyard, which has none while Yixlid Jailer takes its abilities.
pub fn has_freerunning(q: &dyn Query, card: ObjectId) -> bool {
    has_way_of_its_own(q, card, WayKind::Freerunning)
}
