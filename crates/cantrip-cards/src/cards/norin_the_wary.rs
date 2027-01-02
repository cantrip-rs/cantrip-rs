use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

/// "When a player casts a spell or a creature attacks" (CR 603.2): each spell, and each creature that attacks, Norin among
/// them (the ruling).
fn a_spell_is_cast_or_a_creature_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::a_player_casts_a_spell(q, me.source, event).or_else(|| triggers::a_creature_attacks(q, me, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::ATTACKS.0), a_spell_is_cast_or_a_creature_attacks),
        delayed::exile_this_then_return_at_next_end_step_0,
        "When a player casts a spell or a creature attacks, exile Norin. Return it to the battlefield under its owner's control at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return it to the battlefield under its owner's control.")],
    ..oracle::NORIN_THE_WARY
};
