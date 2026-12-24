use cantrip_api::*;
use cantrip_mechanics::{effects, protection};
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a multicolored spell" (CR 603.2): a spell of two or more colors as it is on the stack (CR 105.2b,
/// 601.2i), so a hybrid spell is one whatever paid for it.
fn an_opponent_casts_a_multicolored_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player != me.controller && q.chars(*spell).colors.0.count_ones() >= 2 => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, an_opponent_casts_a_multicolored_spell),
        effects::gain_one_life,
        "Whenever an opponent casts a multicolored spell, you gain 1 life.",
    )],
    statics: &[protection::from_multicolored("Protection from multicolored")],
    ..oracle::SOLDIER_OF_THE_PANTHEON
};
