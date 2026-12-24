use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, targets};
use cantrip_oracle as oracle;

/// Each mode has its own target (CR 700.2c). Entwined, the damage comes first, then the pump (CR 702.42b), and a target no
/// longer legal takes only its own part with it (CR 608.2b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::damage_first_target::<5>, "Flourishing Strike deals 5 damage to target creature with flying.")
        .targets(&[targets::CREATURE_WITH_FLYING]),
    mode(effects::target_creature_gets::<3, 3>, "Target creature gets +3/+3 until end of turn.").targets(&[targets::CREATURE]),
]);

/// "Entwine {2}{G}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}{G}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2}{G} (choose both)"],
    ..oracle::FLOURISHING_STRIKE
};
