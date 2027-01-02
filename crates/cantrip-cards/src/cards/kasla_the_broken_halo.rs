use cantrip_api::*;
use cantrip_mechanics::{convoke, effects};
use cantrip_oracle as oracle;

/// "Whenever you cast another spell that has convoke" (CR 603.2, 601.2i): the spell as it became cast. A copy is not cast.
fn you_cast_another_spell_with_convoke(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && *spell != me.source && convoke::spell_has_convoke(q, *spell, *player) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_another_spell_with_convoke),
        effects::scry_then_draw::<2>,
        "Whenever you cast another spell that has convoke, scry 2, then draw a card.",
    )],
    ..oracle::KASLA_THE_BROKEN_HALO
};
