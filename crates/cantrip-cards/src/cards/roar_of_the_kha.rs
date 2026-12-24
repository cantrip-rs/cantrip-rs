use cantrip_api::*;
use cantrip_mechanics::{effects, entwine};
use cantrip_oracle as oracle;

/// Each mode is chosen on its own (CR 700.2). Entwined, the pump comes first, then the untap (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(effects::creatures_you_control_get::<1, 1>, "Creatures you control get +1/+1 until end of turn."),
    mode(effects::untap_all_creatures_you_control, "Untap all creatures you control."),
]);

/// "Entwine {1}{W}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{1}{W}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {1}{W} (choose both)"],
    ..oracle::ROAR_OF_THE_KHA
};
