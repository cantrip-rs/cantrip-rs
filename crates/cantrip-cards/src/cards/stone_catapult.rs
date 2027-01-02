use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Target tapped nonblack creature" (CR 115.1): a tapped creature on the battlefield that is not black, judged again as the
/// ability resolves (CR 608.2b).
fn tapped_nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::is_a_creature(q, t)
        && matches!(t, Target::Object(id) if q.obj(id).tapped && !q.chars(id).colors.has(q.words(asker.source).color(Color::Black)))
}

/// "{T}: Destroy target tapped nonblack creature. Activate only during your turn, before attackers are declared." (CR 506.8a, 506.8d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::destroy_first_target, "{T}: Destroy target tapped nonblack creature. Activate only during your turn, before attackers are declared.")
            .targets(&[target(tapped_nonblack_creature)])
            .condition(combat::during_your_turn_before_attackers),
    ],
    ..oracle::STONE_CATAPULT
};
