//! Conspire (CR 702.78a): "As an additional cost to cast this spell, you may tap two untapped creatures you control that
//! share a color with it. When you do, copy it and you may choose new targets for the copy." A spell with several instances
//! of it pays each separately and each copies for its own payment (CR 702.78b), each with creatures of its own (CR 118.3).
//! The Shadowmoor block's cards print it (Burn Trail, Disturbing Plot); Raiding Schemes ("Each noncreature spell you cast has
//! conspire") and Wort, the Raidmother give it to spells.
//!
//! A card that prints it gives `OPTIONAL` as its `optional_cost`, two labels for the announcement ("cast without conspire", then
//! paying it) as its `labels`, and `printed(text)` among its `abilities`.
//!
//! A giving card lists `trigger(text)` among its `delayed` abilities, grants it with `statics::grant_delayed_ability`, and
//! gives two labels for the announcement ("cast without conspire", then paying it) as its `labels`.

use cantrip_api::*;

/// An untapped creature you control that shares a color with the spell being cast (CR 702.78a), read as the cost is paid.
fn untapped_creature_sharing_a_color(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.controller(id) == asker.controller
        && !q.obj(id).tapped
        && q.chars(id).is(CardType::Creature)
        && q.chars(id).colors.intersects(q.chars(asker.source).colors)
}

/// Conspire's additional cost: "you may tap two untapped creatures you control that share a color with it".
pub const OPTIONAL: OptionalCost = OptionalCost::new(Cost::tap_untapped(2, untapped_creature_sharing_a_color));

/// "When you cast this spell, if its conspire cost was paid" (CR 702.78a, 603.4), of the instance the card prints: it functions
/// on the stack, and a cast without the cost paid triggers nothing. An instance given by another object has its own payment
/// (`trigger`, CR 702.78b) and does not count here.
fn conspire_paid(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if *spell == source && q.obj(source).paid > 0 => Some(Fired { subject: Target::None, data: [0, 0] }),
        _ => None,
    }
}

/// "Copy it. You may choose new targets for the copy" (CR 707.10, 707.10c).
fn copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_spell(item.object, item.controller, true)?;
    Ok(())
}

/// The conspire ability a spell has from another object; `text` is the giving card's reminder text.
pub const fn trigger(text: &'static str) -> AbilityDef {
    paid_as_it_is_cast(OPTIONAL, copy_it, text)
}

/// The conspire trigger of a card that prints the keyword, beside `OPTIONAL` as its `optional_cost`; `text` is the card's own
/// keyword and reminder text.
pub const fn printed(text: &'static str) -> AbilityDef {
    triggered(when_this_spell_is_cast(conspire_paid), copy_it, text)
}
