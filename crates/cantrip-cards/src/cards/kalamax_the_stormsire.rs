use cantrip_api::*;
use cantrip_mechanics::{copy, cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

fn instant(chars: &Chars) -> bool {
    chars.is(CardType::Instant)
}

/// "Whenever you cast your first instant spell each turn, if Kalamax is tapped" (CR 603.2, 603.4): an instant its controller casts,
/// with no other instant cast by them this turn before it (CR 601.2i); the intervening "if" is `triggers::this_is_tapped`. The spell
/// rides along as the trigger's subject, for "copy that spell".
fn first_instant_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if *player != me.controller {
        return None;
    }
    if cost_reduction::first_spell_you_cast_this_turn(q, *spell, *player, instant) { Fired::about(Target::Object(*spell)) } else { None }
}

/// "Whenever you copy an instant spell" (CR 707.10): a copy made by this ability's controller, of an instant spell on the stack. A copy
/// is not cast, so it is not a cast trigger (CR 707.10); the copy event is the one that sets this off.
fn you_copy_an_instant(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Copied { .. } = event else { return None };
    let (spell, player) = triggers::instant_or_sorcery_cast_or_copied(q, event)?;
    if player == me.controller && q.chars(spell).is(CardType::Instant) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, first_instant_you_cast),
            copy::copy_the_cast_spell,
            "Whenever you cast your first instant spell each turn, if Kalamax is tapped, copy that spell. You may choose new targets for the copy.",
        )
        .condition(triggers::this_is_tapped),
        triggered(
            when_asked(EventMask::COPIED, you_copy_an_instant),
            effects::counters_on_self::<{ CounterKind::PlusOne as usize }, 1>,
            "Whenever you copy an instant spell, put a +1/+1 counter on Kalamax.",
        ),
    ],
    ..oracle::KALAMAX_THE_STORMSIRE
};
