use cantrip_api::*;
use cantrip_mechanics::{effects, lands_you_control, targets};
use cantrip_oracle as oracle;

/// "Activate only if an opponent controls four or more lands." (CR 602.5b): one opponent with four of their own, read only as
/// the ability is activated (the ruling).
fn an_opponent_controls_four_or_more_lands(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|opponent| lands_you_control(q, opponent) >= 4)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}, {T}").and(SACRIFICE_THIS),
            effects::destroy_first_target,
            "{1}, {T}, Sacrifice this land: Destroy target nonbasic land. Activate only if an opponent controls four or more lands.",
        )
        .targets(&[targets::NONBASIC_LAND])
        .condition(an_opponent_controls_four_or_more_lands),
    ],
    ..oracle::TECTONIC_EDGE
};
