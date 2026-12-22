use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP,
            effects::tap_target_it_doesnt_untap_while_this_remains_tapped,
            "{T}: Tap target land. It doesn't untap during its controller's untap step for as long as this creature remains tapped.",
        )
        .targets(&[targets::LAND]),
    ],
    may_not_untap: true,
    ..oracle::MANA_LEECH
};
