//! Blitz [cost] (CR 702.152a): "You may cast this card by paying [cost] rather than its mana cost," "If this spell's blitz
//! cost was paid, sacrifice the permanent this spell becomes at the beginning of the next end step," and "As long as this
//! permanent's blitz cost was paid, it has haste and 'When this permanent is put into a graveyard from the battlefield, draw a
//! card.'" Riveteers Decoy, Mezzio Mugger and Caldaia Guardian print it.
//!
//! A card with blitz lists `way(cost, text)` as its only alternative cost, `RIDERS` as its `end_step_riders`, `DELAYED` as its
//! `delayed` abilities and `HASTE_AND_DRAW` among its `statics`. The way casts it; the core creates the delayed ability as the
//! permanent the spell becomes is put onto the battlefield (CR 608.3g, 603.7a), about that permanent and for the player who
//! controlled the spell as it resolved (CR 603.7d), so a countered spell leaves none. A copy of the spell had the blitz cost paid
//! too (CR 707.10), and the token it becomes is sacrificed; a permanent that only copies a blitzed one did not (the ruling).
//!
//! Tenacious Underdog and Sabin, Master Monk also "may cast this card from your graveyard using its blitz ability": their
//! second way is `from_graveyard`, and `RIDERS_OF_BOTH_WAYS` their riders.
//!
//! ```ignore
//! ways: &[blitz::way(mana("{3}{G}"), "Blitz {3}{G}")],
//! end_step_riders: blitz::RIDERS,
//! delayed: blitz::DELAYED,
//! statics: &[blitz::HASTE_AND_DRAW],
//! ```
//!
//! A permanent that gives spells blitz (Henzie "Toolbox" Torre) lists `granted(applies, text)` among its `spell_alternatives` and
//! `GIVEN` as its `delayed`. Each blitz ability speaks only of the cost paid for it (CR 702.152b): a card with its own, cast for the
//! one it is given, has the given one's haste, draw and sacrifice and none of its own.

use cantrip_api::*;

/// The alternative cost of blitz: `cost` rather than the mana cost (CR 118.9), at the times the creature spell could be cast.
/// It is the card's first way, as `RIDERS` pairs it. `text` is the keyword as printed ("Blitz {3}{G}").
pub const fn way(cost: ManaCost, text: &'static str) -> WayDef {
    way_with_cost(Cost::mana(cost), text)
}

/// `way` for a blitz cost with more than mana in it: Tenacious Underdog's "Blitz—{2}{B}{B}, Pay 2 life" and Sabin, Master
/// Monk's "Blitz—{2}{R}{R}, Discard a card".
pub const fn way_with_cost(cost: Cost, text: &'static str) -> WayDef {
    cantrip_api::way(cost, ZoneKind::Hand, text).kind(WayKind::Blitz)
}

/// "You may cast this card from your graveyard using its blitz ability": the same blitz cost paid for the card in its owner's
/// graveyard, and only there (CR 601.3), so the spell's blitz cost was paid. The card's second way. Tenacious Underdog and
/// Sabin, Master Monk print it.
pub const fn from_graveyard(cost: Cost, text: &'static str) -> WayDef {
    cantrip_api::way(cost, ZoneKind::Graveyard, text).kind(WayKind::Blitz).only_from()
}

/// Blitz's sacrifice is the first of `DELAYED` and its way the card's first: the end-step rider pairs them.
pub const RIDERS: &[(u8, u8)] = &[(1, 0)];

/// `RIDERS` of a card whose second way is `from_graveyard`: either way, the permanent is sacrificed.
pub const RIDERS_OF_BOTH_WAYS: &[(u8, u8)] = &[(1, 0), (2, 0)];

/// Where `DELAYED` and `GIVEN` have the delayed sacrifice, the ability a blitzed permanent has, and - `GIVEN` alone - the static
/// ability by which one whose blitz was given has it.
const SACRIFICE: u8 = 0;
const DRAW: u8 = 1;
const HAS_HASTE_AND_DRAW: u8 = 2;

/// The delayed sacrifice, and the ability a blitzed permanent has.
pub const DELAYED: &[AbilityDef] = &[
    delayed_trigger(sacrifice, "Sacrifice it."),
    triggered(crate::triggers::THIS_DIES, crate::effects::draw_a_card, "When this creature dies, draw a card."),
];

/// Blitz a permanent gives to spells, its cost "equal to its mana cost" (CR 702.152a, 118.9, 604): "each creature spell you cast with
/// mana value 4 or greater has blitz" (Henzie "Toolbox" Torre). `applies` says which spells have it, of the spell itself and no zone
/// (`SpellAlternative::applies`), and `text` is what the menu calls it. The card lists `GIVEN` as its `delayed` abilities. A spell
/// cast for it, and the permanent it becomes, keeps the haste and the draw whatever becomes of the giver (CR 611.3d, 400.7b); it is
/// sacrificed only if the spell still had blitz as it resolved (CR 608.3g, 611.3b).
pub const fn granted(applies: fn(&dyn Query, &Asker, ObjectId, PlayerId) -> bool, text: &'static str) -> SpellAlternative {
    SpellAlternative {
        text,
        applies,
        cost: InsteadOfManaCost::ItsManaCost(Cost::NONE),
        kind: WayKind::Blitz,
        gains: Some(HAS_HASTE_AND_DRAW),
        end_step_rider: Some(SACRIFICE),
        ..SpellAlternative::PLAIN
    }
}

/// The `delayed` abilities of a card that gives blitz (`granted`): `DELAYED`, and what a spell cast for it gains, which holds only of
/// the object it was given to, so a copy of the permanent has none of it (CR 707.2, the ruling).
pub const GIVEN: &[AbilityDef] = &[DELAYED[SACRIFICE as usize], DELAYED[DRAW as usize], AbilityDef::Static(static_ability(Layer::Ability, crate::statics::itself, have_haste_and_draw, HASTE_AND_DRAW_TEXT))];

/// Sacrifice the permanent the blitzed spell became (CR 702.152a, 608.3g), if it is still there: only that object, one move on
/// from the spell, not what it became after leaving (CR 400.7). The ability's controller sacrifices it, so nothing happens
/// while another player controls it (CR 701.21a).
fn sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let Some(now) = g.obj(spell).became else { return Ok(()) };
    if g.obj(now).zone.is(ZoneKind::Battlefield) {
        g.sacrifice(item.controller, &[now]);
    }
    Ok(())
}

fn blitzed(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && crate::history::cast_by_own_way(view.cards(), view.state().obj(source), WayKind::Blitz)
}

fn have_haste_and_draw(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    crate::statics::have_haste(view, source, chars);
    crate::statics::has_delayed_ability::<DRAW>(view, source, chars);
}

/// "As long as this permanent's blitz cost was paid, it has haste and 'When this permanent is put into a graveyard from the
/// battlefield, draw a card.'" (CR 702.152a, 613.1f): one effect, in layer 6, so an effect that removes its abilities after it
/// was cast takes both.
pub const HASTE_AND_DRAW: StaticDef = static_ability(Layer::Ability, blitzed, have_haste_and_draw, HASTE_AND_DRAW_TEXT);

const HASTE_AND_DRAW_TEXT: &str = "As long as this permanent's blitz cost was paid, it has haste and \"When this permanent is put into a graveyard from the battlefield, draw a card.\"";
