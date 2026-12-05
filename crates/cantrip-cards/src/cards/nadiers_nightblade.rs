use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a token you control leaves the battlefield" (CR 603.6c, 603.10a, 111.7): any token, creature or not, leaving for
/// any zone, looked back on as it last was on the battlefield, under the controller it last had - one trigger for each token,
/// this permanent leaving beside them still seeing them. A token phasing out does not leave (CR 702.26d).
fn token_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. } if from.is(ZoneKind::Battlefield) && q.obj(*old).token && q.obj(*old).controller == me.controller => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, token_you_control_leaves),
        effects::each_opponent_loses_1_life_you_gain_1,
        "Whenever a token you control leaves the battlefield, each opponent loses 1 life and you gain 1 life.",
    )],
    ..oracle::NADIERS_NIGHTBLADE
};
