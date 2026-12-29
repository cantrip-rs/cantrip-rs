use cantrip_api::*;
use cantrip_mechanics::{devoid, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice a nontoken permanent" (CR 701.21a, 603.10a, 111.7): judged as it was as it left, one sacrificed as a cost
/// and this creature itself counting. One trigger for each permanent (CR 603.2c).
fn you_sacrifice_a_nontoken_permanent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::sacrificed_by(q, me.controller, event)?;
    if q.obj(old).token { None } else { Fired::PLAIN }
}

/// Devoid is colorless (CR 702.114a); menace is a core keyword of the card's JSON, with no code here.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_nontoken_permanent),
        tokens::create_an_eldrazi_spawn,
        "Whenever you sacrifice a nontoken permanent, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::SKITTERING_PRECURSOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
