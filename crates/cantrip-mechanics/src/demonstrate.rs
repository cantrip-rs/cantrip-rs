//! Demonstrate (CR 702.144a): "When you cast this spell, you may copy it and you may choose new targets for the copy. If you
//! copy the spell, choose an opponent. That player copies the spell and may choose new targets for that copy." The Strixhaven
//! Commander decks' Techniques print it (Replication Technique, Healing Technique); Elda, Conjurer of Spectacle, The Twelfth
//! Doctor and Silverquill Lecturer give it to spells.
//!
//! A card that prints it lists `trigger(text)` among its `abilities`. A giving card lists the same `trigger(text)` among its
//! `delayed` abilities and grants it with `statics::grant_delayed_ability`: the spell has it on the stack as it becomes cast,
//! when it triggers.

use cantrip_api::*;

use crate::{choose, effects};

const OFFER: Question = Question::new("CopySpell", "copy this spell?", "If you do, an opponent you choose also copies it", "Copy it", "Don't copy");

/// "When you cast this spell" (CR 601.2i, 113.6k). A copy is not cast (CR 707.10), so a copy's demonstrate never triggers.
fn cast_this_spell(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if *spell == source => Some(Fired { subject: Target::None, data: [0, 0] }),
        _ => None,
    }
}

/// The ability's controller may copy the spell, and one opponent they choose - an untargeted choice, made as the ability
/// resolves (CR 608.2d) - then copies it too. Each player controls their own copy and may choose its new targets (CR 707.10,
/// 707.10c), so "you" on the opponent's copy is that opponent. The opponent's copy is put on the stack last and resolves first.
/// Both are copies of the spell as it is on the stack, or as it last was there if it was countered in response (CR 707.10,
/// 608.2h). A copy of a permanent spell becomes a token as it resolves (CR 608.3f). Declined, or with the spell not copied,
/// no opponent is chosen; with no opponent left in the game, only the controller has a copy.
fn copy_it_then_an_opponent_does(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&OFFER))? || g.copy_spell(item.object, you, true)?.is_none() {
        return Ok(());
    }
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    if let Some(opponent) = choose::player(g, you, item.object, opponents, "also copies the spell", 1)? {
        g.copy_spell(item.object, opponent, true)?;
    }
    Ok(())
}

/// The demonstrate trigger, printed or given; `text` is the card's own keyword and reminder text.
pub const fn trigger(text: &'static str) -> AbilityDef {
    triggered(when_this_spell_is_cast(cast_this_spell), copy_it_then_an_opponent_does, text)
}
