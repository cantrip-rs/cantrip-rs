use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever an opponent commits a crime" (CR 700.13): once for each spell or ability of theirs that commits one.
fn an_opponent_commits_a_crime(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CrimeCommitted { player, .. } if *player != me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[triggered(
        when_asked(EventMask::CRIME, an_opponent_commits_a_crime),
        effects::proliferate,
        "Whenever an opponent commits a crime, proliferate.",
    )],
    ..oracle::PATROLLING_PEACEMAKER
};
