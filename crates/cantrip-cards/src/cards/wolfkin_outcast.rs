use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::is_wolf_or_werewolf;
use cantrip_mechanics::triggers::{dying, Which};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if you control a Wolf or Werewolf." (CR 601.2f, 118.7a): judged once, whatever number of them
/// the caster controls. It is Wolfkin Outcast that is cast at night too, and so it costs less then as well (the ruling).
fn less_if_you_control_a_wolf_or_werewolf(q: &dyn Query, source: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if q.permanents_of(player).into_iter().any(|id| is_wolf_or_werewolf(q, source, id)) { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "Whenever this creature or another Wolf or Werewolf you control dies" (CR 700.4, 603.10a): this creature whatever its types,
/// another one as it last was on the battlefield, its type and its controller alike. One for each that dies.
fn this_or_a_wolf_or_werewolf_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    dying(q, me.source, Which::ThisOrAnother, event, |q, old| q.controller(old) == me.controller && is_wolf_or_werewolf(q, me.source, old))
        .and(Fired::PLAIN)
}

/// The nightbound face, Wedding Crasher.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_a_wolf_or_werewolf_dies),
        effects::draw_a_card,
        "Whenever this creature or another Wolf or Werewolf you control dies, draw a card.",
    )],
    ..oracle::WEDDING_CRASHER
};

/// The daybound face, Wolfkin Outcast.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_if_you_control_a_wolf_or_werewolf],
    back: Some(&BACK),
    ..oracle::WOLFKIN_OUTCAST
};
