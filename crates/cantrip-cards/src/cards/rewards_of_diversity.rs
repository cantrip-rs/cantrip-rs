use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a multicolored spell" (CR 603.2, 105.2b, 601.2i): an opponent's spell of two or more colours as it
/// is on the stack.
fn opponent_casts_a_multicolored_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if q.chars(*spell).colors.0.count_ones() >= 2 => {
            cantrip_mechanics::triggers::an_opponent_casts_a_spell(q, me, event)
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, opponent_casts_a_multicolored_spell),
        |g, item| effects::gain_life(g, item, 4),
        "Whenever an opponent casts a multicolored spell, you gain 4 life.",
    )],
    ..oracle::REWARDS_OF_DIVERSITY
};
