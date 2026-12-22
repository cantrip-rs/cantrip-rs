use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "Target Thrull" (CR 115.1).
fn target_thrull(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Thrull])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP,
            effects::gain_control_of_target_while_you_control_source,
            "{T}: Gain control of target Thrull for as long as you control this creature.",
        )
        .targets(&[target(target_thrull)]),
    ],
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Thrull) }>,
            statics::plus_pt::<1, 1>,
            "Thrull creatures get +1/+1.",
        ),
    ],
    ..oracle::THRULL_CHAMPION
};
