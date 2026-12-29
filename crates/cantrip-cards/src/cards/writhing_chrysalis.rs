use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, tokens, triggers, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice another Eldrazi" (CR 701.21a, 205.3m): a permanent of yours other than this one, an Eldrazi as it last was on
/// the battlefield, the creature type read through the words of this creature's text (CR 612.2).
fn you_sacrifice_another_eldrazi(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::sacrificed_by(q, me.controller, event).filter(|&old| old != me.source)?;
    if q.chars(old).has_subtype(q.words(me.source).subtype(Subtype::Eldrazi)) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(
            CAST_THIS_SPELL,
            tokens::create_eldrazi_spawns::<2>,
            "When you cast this spell, create two 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\"",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_sacrifice_another_eldrazi),
            effects::plus_one_counter_on_this,
            "Whenever you sacrifice another Eldrazi, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::WRITHING_CHRYSALIS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
