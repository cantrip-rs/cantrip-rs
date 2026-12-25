use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, triggers};
use cantrip_oracle as oracle;

/// "When you next cast an instant spell, cast a sorcery spell, or activate a loyalty ability" (CR 603.7b, 606.2): whichever comes
/// first, about that spell or ability on the stack.
fn instant_sorcery_or_loyalty_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if let Event::SpellCast { .. } = event {
        return triggers::you_cast_instant_or_sorcery(q, me, event);
    }
    triggers::loyalty_ability_you_activated(q, me, event)?;
    Fired::about(triggers::activated_ability_on_stack(q, event)?)
}

/// Repeated Reverberation is itself already cast, so it is not that spell; the watch ends with the turn.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], delayed::watch_for_the_next::<0>),
    delayed: &[triggered(
        when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::ABILITY_ACTIVATED.0), instant_sorcery_or_loyalty_ability),
        |g, item| copy::copy_that_spell_or_ability_times(g, item, 2),
        "When you next cast an instant spell, cast a sorcery spell, or activate a loyalty ability this turn, copy that spell or ability twice. You may choose new targets for the copies.",
    )],
    ..oracle::REPEATED_REVERBERATION
};
