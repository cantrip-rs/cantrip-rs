use cantrip_api::*;
use cantrip_mechanics::{players, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts an instant or sorcery spell" (CR 603.2, 601.2i): the ability is about the spell, and `data[0]` is the
/// player who cast it, whom "each other player" leaves out.
fn a_player_casts_an_instant_or_sorcery(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::SpellCast { player, .. } = *event else { return None };
    let fired = triggers::player_casts_an_instant_or_sorcery_spell(q, source, event)?;
    Some(Fired { data: [u32::from(player.0), 0], ..fired })
}

/// "Each other player copies that spell. Each of those players may choose new targets for their copy" (CR 707.10, 707.10c, 101.4): in
/// turn order from the active player, each puts their copy onto the stack and chooses its targets before the next, so the last copy
/// resolves first. No one may decline the copy.
fn each_other_player_copies_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let caster = PlayerId(item.data[0] as u8);
    let others: Vec<PlayerId> = g.state().apnap().filter(|&p| p != caster).collect();
    players::each_in_turn(g, &others, |g, player| g.copy_spell(spell, player, true).map(drop))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, a_player_casts_an_instant_or_sorcery),
        each_other_player_copies_it,
        "Whenever a player casts an instant or sorcery spell, each other player copies that spell. Each of those players may choose new targets for their copy.",
    )],
    ..oracle::HIVE_MIND
};
