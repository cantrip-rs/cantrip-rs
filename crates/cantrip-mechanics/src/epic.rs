//! Epic (CR 702.50a): "For the rest of the game, you can't cast spells," and "At the beginning of each of your upkeeps for the
//! rest of the game, copy this spell except for its epic ability. If the spell has any targets, you may choose new targets for the
//! copy." Endless Swarm, Enduring Ideal, Eternal Dominion, Neverending Torment and Undying Flames print it.
//!
//! A card with epic ends its spell effect with `epic(g, item)`, as epic is the last of its spell abilities, and lists
//! `epic::TRIGGER` first among its `delayed` abilities. A spell that is countered, or whose every target is illegal, never gets there,
//! so it does neither. The delayed triggered ability is no ability of the card: it lasts for the rest of the game whatever happens
//! to the card. Each copy keeps the modes, targets and X of the spell that resolved (CR 707.10), and reads the rest of the game as it
//! is when the copy resolves.

use cantrip_api::*;

/// Epic's two spell abilities (CR 702.50a), run as the spell resolves: its controller can't cast spells for the rest of the game, from
/// any zone (CR 702.50b: abilities, lands and copies put onto the stack are none), and a delayed triggered ability copies it at the
/// beginning of each of their upkeeps (CR 603.7). Nothing for a copy made "except for its epic ability", nor for a copy of that
/// copy (CR 707.9b).
pub fn epic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.copiable_values(item.object).has_no_epic() {
        return Ok(());
    }
    g.end_sentence();
    let you = item.controller;
    g.add_player_effect(you, item.object, EffectKind::CantCastSpellsFrom(you, CastZones::ALL), Duration::Indefinite);
    let card = g.obj(item.object).card;
    g.delayed_trigger(
        DelayedWhen::EachStep { step: Step::Upkeep, on_turn_of: Some(you) },
        item.object,
        you,
        AbilityRef::delayed(card, 0),
        Target::None,
    );
    Ok(())
}

/// "Copy this spell except for its epic ability" (CR 707.9, 707.10): as it last was on the stack, new targets offered if it has any
/// (CR 707.10c).
fn copy_without_epic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let values = g.copiable_values(item.object).without_epic();
    g.copy_spell_as(item.object, item.controller, true, values)?;
    Ok(())
}

pub const TRIGGER: AbilityDef = delayed_trigger(
    copy_without_epic,
    "Epic: at the beginning of each of your upkeeps for the rest of the game, copy this spell except for its epic ability. You may choose new targets for the copy.",
);
