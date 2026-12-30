use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an artifact is put into a graveyard from the battlefield or is put into exile from the battlefield" (CR 603.10a), looked
/// back on: any artifact, a token too, whoever controlled it, each its own event.
fn an_artifact_is_put_into_a_graveyard_or_exile(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, from, to, .. } = *event else { return None };
    let gone = from.is(ZoneKind::Battlefield) && (to.is(ZoneKind::Graveyard) || to.is(ZoneKind::Exile));
    if gone && q.chars(old).is(CardType::Artifact) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            |g, item| each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| !q.chars(id).is(CardType::Land)),
            "Spear of the Void Dragon \u{2014} Whenever this creature attacks, each opponent sacrifices a nonland permanent of their choice.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_artifact_is_put_into_a_graveyard_or_exile),
            effects::two_plus_one_counters_on_this,
            "Matter Absorption \u{2014} Whenever an artifact is put into a graveyard from the battlefield or is put into exile from the battlefield, put two +1/+1 counters on this creature.",
        ),
    ],
    ..oracle::SHARD_OF_THE_VOID_DRAGON
};
