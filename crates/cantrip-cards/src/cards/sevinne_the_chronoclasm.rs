use cantrip_api::*;
use cantrip_mechanics::{copy, prevention, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast your first instant or sorcery spell from your graveyard each turn" (CR 603.2, 601.2a, 109.5): an instant or
/// sorcery cast from its controller's own graveyard (`triggers::you_cast_a_spell_from_your_graveyard`), and the first such spell
/// its controller cast this turn. The history holds the casts as they were made, the one being cast among them, so it is the first
/// when it is the only one of those so far. A cast from a graveyard later in the turn is not, and one from another player's
/// graveyard (a card is in its owner's, CR 404.1) doesn't count.
fn first_instant_or_sorcery_from_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_a_spell_from_your_graveyard(q, me, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    if !(q.chars(*spell).is(CardType::Instant) || q.chars(*spell).is(CardType::Sorcery)) {
        return None;
    }
    let so_far = q
        .history()
        .casts_by(me.controller)
        .filter(|cast| cast.from == ZoneKind::Graveyard && q.obj(cast.spell).owner == me.controller)
        .filter(|cast| cast.is(CardType::Instant) || cast.is(CardType::Sorcery))
        .count();
    (so_far == 1).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to it",
        applies: prevention::damage_to_this,
        amount: PreventionAmount::All,
        then: None,
    }],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, first_instant_or_sorcery_from_your_graveyard),
        copy::copy_the_cast_spell,
        "Whenever you cast your first instant or sorcery spell from your graveyard each turn, copy that spell. You may choose new targets for the copy.",
    )],
    ..oracle::SEVINNE_THE_CHRONOCLASM
};
