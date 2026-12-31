use cantrip_api::*;
use cantrip_mechanics::effects::all_creatures_get;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::statics::you_control_a;
use cantrip_oracle as oracle;

/// "If an opponent controls a Plains and you control a Swamp" (CR 118.9, 205.3i): land types, not names, each read through the
/// spell's words (CR 612), as the casting begins (CR 601.2b). Any one opponent's Plains will do.
fn an_opponent_has_a_plains_and_you_a_swamp(q: &dyn Query, asker: &Asker) -> bool {
    you_control_a::<{ sub(Subtype::Swamp) }>(q, asker)
        && q.state().opponents(asker.controller).any(|p| you_control_a::<{ sub(Subtype::Plains) }>(q, &Asker::spell(asker.source, p)))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], all_creatures_get::<-2, -2>),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost").condition(an_opponent_has_a_plains_and_you_a_swamp)],
    ..oracle::MASSACRE
};
