use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts an instant or sorcery spell" (CR 603.2, 601.2i): the ability is about the spell, and `data[0]` is the
/// player who cast it, "that player", whoever controls the spell by the time the ability resolves.
fn a_player_casts_an_instant_or_sorcery(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::SpellCast { player, .. } = *event else { return None };
    let fired = triggers::player_casts_an_instant_or_sorcery_spell(q, source, event)?;
    Some(Fired { data: [u32::from(player.0), 0], ..fired })
}

/// "That player copies it and may choose new targets for the copy" (CR 707.10, 707.10c): the player who cast the spell controls the
/// copy and chooses, not this ability's controller. A spell that has left the stack is copied as it last was there (CR 608.2h).
fn that_player_copies_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    g.copy_spell(spell, PlayerId(item.data[0] as u8), true)?;
    Ok(())
}

/// "Until end of turn, whenever ..." (CR 603.7b): a delayed triggered ability that triggers each time, once for each Bonus Round.
fn copy_each_spell_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], copy_each_spell_this_turn),
    delayed: &[triggered(
        when(EventMask::SPELL_CAST, a_player_casts_an_instant_or_sorcery),
        that_player_copies_it,
        "Whenever a player casts an instant or sorcery spell, that player copies it and may choose new targets for the copy.",
    )],
    ..oracle::BONUS_ROUND
};
