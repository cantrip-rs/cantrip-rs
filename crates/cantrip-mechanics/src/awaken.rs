//! Awaken N—[cost] (CR 702.113a): "You may pay [cost] rather than pay this spell's mana cost as you cast this spell" and "If this
//! spell's awaken cost was paid, put N +1/+1 counters on target land you control. That land becomes a 0/0 Elemental creature with
//! haste. It's still a land." Boiling Earth, Clutch of Currents and Planar Outburst print it.
//!
//! A card with awaken lists `way(cost, text)` among its `ways`, an alternative cost (CR 118.9) that names no zone, and its spell's
//! effect ends with `awaken(g, item, N)`. The land is a target only of a spell cast for that cost (CR 702.113b): the core adds it
//! after the spell's own targets (`intrinsic::AWAKEN_TARGET`), so the card declares its own alone. The card's own instructions are
//! done first and each judges its own target: with one of the two illegal the rest is still done (CR 608.2b).
//!
//! ```ignore
//! spell: spell(&[targets::CREATURE], effect),
//! ways: &[awaken::way(mana("{4}{U}"), "Awaken 3\u{2014}{4}{U}")],
//! ```

use cantrip_api::*;

/// The alternative cost of awaken: `cost` rather than the mana cost (CR 702.113a, 118.9). `text` is the keyword as printed ("Awaken
/// 3—{4}{U}").
pub const fn way(cost: ManaCost, text: &'static str) -> WayDef {
    cantrip_api::way(Cost::mana(cost), ZoneKind::Hand, text).kind(WayKind::Awaken)
}

/// "If this spell's awaken cost was paid, put `n` +1/+1 counters on target land you control. That land becomes a 0/0 Elemental creature
/// with haste. It's still a land." (CR 702.113a), for as long as it is on the battlefield (CR 611.2a). A copy of the spell had it paid
/// too (CR 707.10). The land is the spell's last target; nothing is done where it is no longer legal (CR 608.2b). The counters and the
/// becoming are one instruction, so nothing sees the land as a 0/0 without them or as a land with counters alone.
pub fn awaken(g: &mut dyn Game, item: &StackItem, n: i32) -> Result<(), Suspend> {
    if !crate::history::cast_by_own_way(g.card_table(), g.obj(item.object), WayKind::Awaken) {
        return Ok(());
    }
    // What the card's own instructions did is judged before these (CR 603.8, 608.2c).
    g.end_sentence();
    let Some(land) = (item.target_count as usize).checked_sub(1).and_then(|slot| crate::targets::object(g, item, slot)) else { return Ok(()) };
    let elemental = g.words(item.object).subtype(Subtype::Elemental);
    g.one_instruction(&mut |g| {
        g.add_counters(land, CounterKind::PlusOne, n);
        let creature = crate::Animation {
            power: 0,
            toughness: 0,
            colors: None,
            types: TypeSet::NONE,
            subtypes: &[elemental],
            all_creature_types: false,
            replaces_creature_types: false,
            keywords: Keywords::of(&[Keyword::Haste]),
            ability: None,
        };
        crate::animate(g, item.object, land, &creature, Duration::Indefinite);
        Ok(())
    })
}
