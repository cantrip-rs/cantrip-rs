use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{X}").and(TAP),
            effects::tap_target_it_doesnt_untap_while_this_remains_tapped,
            "{X}, {T}: Tap target creature with power X or less. It doesn't untap during its controller's untap step for as long as this artifact remains tapped.",
        )
        .targets(&[targets::CREATURE_WITH_POWER_X_OR_LESS])
        .targets_after_x(),
    ],
    may_not_untap: true,
    ..oracle::ENTRANCING_LYRE
};
