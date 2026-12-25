use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{6}").and(TAP),
            effects::tap_target_it_doesnt_untap_while_this_remains_tapped,
            "{6}, {T}: Tap target creature. It doesn't untap during its controller's untap step for as long as this artifact remains tapped.",
        )
        .targets(&[targets::CREATURE]),
    ],
    may_not_untap: true,
    ..oracle::DESERTERS_QUARTERS
};
