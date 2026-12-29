use cantrip_api::*;
use cantrip_mechanics::{combat, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}"),
        effects::two_plus_one_counters_on_this,
        "{7}: Put two +1/+1 counters on this creature.",
    )],
    block_rules: &[combat::cant_be_blocked_by_artifact_creatures],
    ..oracle::ARGOTHIAN_SPRITE
};
