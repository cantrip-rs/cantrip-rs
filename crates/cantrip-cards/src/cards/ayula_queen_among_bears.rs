use cantrip_api::*;
use cantrip_mechanics::{effects, fight, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Bear" (CR 115.1, 205.3m): a permanent, any controller's, with the creature type Bear as this card's text names it.
fn bear(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Bear])
}

/// "Target Bear you control".
fn bear_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    bear(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

static MODES: ModalDef = modes(&[
    mode(effects::two_plus_one_counters_on_target, "Put two +1/+1 counters on target Bear.").targets(&[target(bear)]),
    mode(fight::first_target_fights_second, "Target Bear you control fights target creature you don't control.")
        .targets(&[target(bear_you_control), targets::CREATURE_YOU_DONT_CONTROL]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Bear) }>),
        &MODES,
        "Whenever another Bear you control enters, choose one — Put two +1/+1 counters on target Bear; or target Bear you control fights target creature you don't control.",
    )],
    ..oracle::AYULA_QUEEN_AMONG_BEARS
};
