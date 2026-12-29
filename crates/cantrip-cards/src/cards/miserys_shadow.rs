use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::{exile_instead_apply, opponents_creature_would_die};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), effects::this_gets::<1, 1>, "{1}: This creature gets +1/+1 until end of turn.")],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        opponents_creature_would_die,
        exile_instead_apply,
        "If a creature an opponent controls would die, exile it instead.",
    )],
    ..oracle::MISERYS_SHADOW
};
