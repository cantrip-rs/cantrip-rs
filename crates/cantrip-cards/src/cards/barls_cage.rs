use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}"),
        effects::target_doesnt_untap_during_its_controllers_next_untap_step,
        "{3}: Target creature doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BARLS_CAGE
};
