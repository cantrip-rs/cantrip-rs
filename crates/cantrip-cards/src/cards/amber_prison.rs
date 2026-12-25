use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{4}").and(TAP),
            effects::tap_target_it_doesnt_untap_while_this_remains_tapped,
            "{4}, {T}: Tap target artifact, creature, or land. That permanent doesn't untap during its controller's untap step for as long as this artifact remains tapped.",
        )
        .targets(&[targets::ARTIFACT_CREATURE_OR_LAND]),
    ],
    may_not_untap: true,
    ..oracle::AMBER_PRISON
};
