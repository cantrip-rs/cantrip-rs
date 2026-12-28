//! Unearth [cost] (CR 702.84a): "[Cost]: Return this card from your graveyard to the battlefield. It gains haste. Exile it
//! at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery." Phyrexian
//! Dragon Engine prints it.
//!
//! A card with unearth lists `ability(cost, text)` among its `abilities` and `EXILE` as its first `delayed` ability. So does a
//! card that gives other cards unearth (Dregscape Sliver), whose static ability grants an `ability(cost, text)` it lists after
//! `EXILE` in its `delayed`: the exile is the granting card's, whatever card has the ability.

use cantrip_api::*;

/// Return the card from the graveyard, hasty, and exile it at the beginning of the next end step (delayed ability 0 of the
/// card this unearth ability is printed on) or if it would leave the battlefield. Nothing if it has left the graveyard.
fn unearth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = item.object;
    if g.obj(card).became.is_some() || !g.obj(card).zone.is(ZoneKind::Graveyard) {
        return Ok(());
    }
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    if !g.is_on_battlefield(returned) {
        return Ok(());
    }
    crate::effects::gain_haste(g, item.object, returned);
    g.exile_on_leave(returned);
    g.delayed_trigger(
        DelayedWhen::Step { step: Step::End, on_turn_of: None },
        card,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        Target::Object(returned),
    );
    Ok(())
}

pub const fn ability(cost: ManaCost, text: &'static str) -> AbilityDef {
    ability_for(Cost::mana(cost), text)
}

/// `ability` for a cost that is not mana (CR 702.84a: "[Cost]"). Salvation Colossus prints "Unearth\u{2014}Pay eight {E}".
pub const fn ability_for(cost: Cost, text: &'static str) -> AbilityDef {
    cantrip_api::ability(cost, unearth, text)
        .sorcery_speed()
        .from(ZoneKind::Graveyard)
}

/// "If it has unearth" (CR 702.84a, 113.3): whether the object has an unearth ability now, printed or given (Dregscape Sliver), among
/// the abilities the layers leave it (CR 613.1f) - whether or not it came back by it. Meticulous Excavation asks it.
pub fn has_unearth(q: &dyn Query, id: ObjectId) -> bool {
    q.chars(id)
        .abilities()
        .any(|r| q.activated_ability(r).is_some_and(|a| std::ptr::fn_addr_eq(a.effect, unearth as Effect)))
}

fn exile_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject
        && g.is_on_battlefield(it)
        && g.obj(it).became.is_none()
    {
        g.exile(it);
    }
    Ok(())
}

pub const EXILE: AbilityDef = delayed_trigger(exile_it, "Exile it.");
