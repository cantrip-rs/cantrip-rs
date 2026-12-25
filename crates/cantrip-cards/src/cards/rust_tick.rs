use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(TAP),
            effects::tap_target_it_doesnt_untap_while_this_remains_tapped,
            "{1}, {T}: Tap target artifact. It doesn't untap during its controller's untap step for as long as this creature remains tapped.",
        )
        .targets(&[targets::ARTIFACT]),
    ],
    may_not_untap: true,
    ..oracle::RUST_TICK
};
