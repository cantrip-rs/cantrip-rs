use cantrip_api::*;
use cantrip_mechanics::{copy, effects};
use cantrip_oracle as oracle;

/// "Whenever [a player] casts an artifact, instant, or sorcery spell" (CR 603.2, 601.2i): who cast it and the spell, read as it stands
/// on the stack; a copy isn't cast (CR 707.10).
fn artifact_instant_or_sorcery_cast(q: &dyn Query, event: &Event) -> Option<(PlayerId, ObjectId)> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    let chars = q.chars(*spell);
    [CardType::Artifact, CardType::Instant, CardType::Sorcery].into_iter().any(|t| chars.is(t)).then_some((*player, *spell))
}

fn you_cast_one(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (_, spell) = artifact_instant_or_sorcery_cast(q, event).filter(|&(player, _)| player == me.controller)?;
    Fired::about(Target::Object(spell))
}

fn an_opponent_casts_one(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (_, spell) = artifact_instant_or_sorcery_cast(q, event).filter(|&(player, _)| player != me.controller)?;
    Fired::about(Target::Object(spell))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_one),
            copy::copy_the_cast_spell,
            "Whenever you cast an artifact, instant, or sorcery spell, copy that spell. You may choose new targets for the copy. This ability triggers only once each turn. (A copy of a permanent spell becomes a token.)",
        )
        .triggers_each_turn(1),
        // Once each turn in all, not once for each opponent.
        triggered(
            when_asked(EventMask::SPELL_CAST, an_opponent_casts_one),
            effects::counter_subject_spell,
            "Whenever an opponent casts an artifact, instant, or sorcery spell, counter that spell. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1),
    ],
    ..oracle::JIN_GITAXIAS_PROGRESS_TYRANT
};
