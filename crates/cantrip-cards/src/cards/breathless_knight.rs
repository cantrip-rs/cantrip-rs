use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "This creature or another creature you control enters, if that creature entered from a graveyard or you cast it from a
/// graveyard" (CR 603.4, 603.6a, 400.7): entered straight from a graveyard, or it was a spell its controller here cast from a
/// graveyard. Both are facts of the past, so the condition reads the same as the ability resolves.
fn creature_you_control_enters_from_a_graveyard_or_your_cast_from_one(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, from, .. } = event else { return None };
    let fired = triggers::creature_you_control_enters(q, me, event)?;
    (from.is(ZoneKind::Graveyard) || history::cast_from_graveyard(q.history(), *old).is_some_and(|cast| cast.player == me.controller)).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_you_control_enters_from_a_graveyard_or_your_cast_from_one),
        effects::plus_one_counter_on_this,
        "Whenever this creature or another creature you control enters, if that creature entered from a graveyard or you cast it from a graveyard, put a +1/+1 counter on this creature.",
    )],
    ..oracle::BREATHLESS_KNIGHT
};
