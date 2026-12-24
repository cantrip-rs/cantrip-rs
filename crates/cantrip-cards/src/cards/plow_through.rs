use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Target Vehicle" (CR 115.1, 301.7): a permanent with the Vehicle subtype, whoever controls it and whether or not it is
/// crewed.
fn vehicle(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Vehicle])
}

static MODAL: ModalDef = modes(&[
    mode(fight::first_target_fights_second, "Target creature you control fights target creature an opponent controls. (Each deals damage equal to its power to the other.)")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS]),
    mode(effects::destroy_first_target, "Destroy target Vehicle.").targets(&[target(vehicle)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::PLOW_THROUGH };
