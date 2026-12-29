use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::statics::you_control_a;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If an opponent controls an Island and you control a Mountain" (CR 118.9, 205.3i): land types, not names, each read through
/// the spell's words (CR 612), as the casting begins.
fn an_opponent_has_an_island_and_you_a_mountain(q: &dyn Query, asker: &Asker) -> bool {
    you_control_a::<{ sub(Subtype::Mountain) }>(q, asker)
        && q.state().opponents(asker.controller).any(|p| you_control_a::<{ sub(Subtype::Island) }>(q, &Asker::spell(asker.source, p)))
}

/// "Destroy target artifact." (CR 701.8a, 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effects::destroy_first_target),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost").condition(an_opponent_has_an_island_and_you_a_mountain)],
    ..oracle::MOGG_SALVAGE
};
