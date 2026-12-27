use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// Defender is a core keyword (CR 702.3), in the content JSON. "When this creature enters, you get {E}{E}{E}{E} (four energy
/// counters)." (CR 603.6a, 107.14). "Pay {E}{E}: This creature can attack this turn as though it didn't have defender." (CR 602.2,
/// 611.2a): the counters are the whole cost, and the shared effect lifts the defender restriction for this turn only.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<4>, "When this creature enters, you get {E}{E}{E}{E} (four energy counters)."),
        ability(
            Cost::pay_energy(2),
            effects::this_can_attack_as_though_it_didnt_have_defender,
            "Pay {E}{E}: This creature can attack this turn as though it didn't have defender.",
        ),
    ],
    ..oracle::HIGHTIDE_HERMIT
};
