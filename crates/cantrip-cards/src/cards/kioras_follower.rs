use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::untap_targets, "{T}: Untap another target permanent.").targets(&[targets::OTHER_PERMANENT]),
    ],
    ..oracle::KIORAS_FOLLOWER
};
