use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: Add {C}." is the artifact's colorless mana ability (CR 605.1a). "{2}, {T}: Scry 1." (CR 701.22a): the cost pays two
/// mana and taps the artifact (CR 602.2).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}").and(TAP), effects::scry_one, "{2}, {T}: Scry 1."),
    ],
    ..oracle::SEERS_LANTERN
};
