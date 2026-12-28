use cantrip_api::*;
use cantrip_mechanics::{behold, effects, targets};
use cantrip_oracle as oracle;

/// "{2}{B}, {T}, Sacrifice a Zombie: Destroy target non-Zombie creature. It can't be regenerated. Activate only as a sorcery."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(TAP).and(sacrifice(1, behold::zombie)),
        effects::destroy_first_target_no_regen,
        "{2}{B}, {T}, Sacrifice a Zombie: Destroy target non-Zombie creature. It can't be regenerated. Activate only as a sorcery.",
    )
    .targets(&[targets::NON_ZOMBIE_CREATURE])
    .sorcery_speed()],
    ..oracle::DEATHMARK_PRELATE
};
