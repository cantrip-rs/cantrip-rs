use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you create or sacrifice a token": a token you created (CR 111.2, 701.7a), or a token of yours that a sacrifice
/// moved from the battlefield, judged as it was when it left (CR 701.21a, 603.10a) - so this creature sacrificed together
/// with tokens still sees them. Each token is its own trigger, however many are created or sacrificed together (CR 603.2c).
fn you_create_or_sacrifice_a_token(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if triggers::created_by(q, me.controller, event).is_some() {
        return Fired::PLAIN;
    }
    let sacrificed = triggers::sacrificed_by(q, me.controller, event)?;
    if q.obj(sacrificed).token { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, you_create_or_sacrifice_a_token),
        effects::each_opponent_loses_1_life,
        "Whenever you create or sacrifice a token, each opponent loses 1 life.",
    )
    .on_sacrifice()],
    ..oracle::MIRKWOOD_BATS
};
