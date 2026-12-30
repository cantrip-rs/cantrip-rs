use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you cast an instant spell" (CR 603.2, 601.2i): an instant you cast, judged as it is cast. A sorcery does not count,
/// which `INSTANT_OR_SORCERY_YOU_CAST` would let through.
fn you_cast_an_instant(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).is(CardType::Instant) => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_instant),
        |g, item| effects::may_pay_to_draw(g, item, cost("{1}")),
        "Whenever you cast an instant spell, you may pay {1}. If you do, draw a card.",
    )],
    ..oracle::LUNAR_MYSTIC
};
