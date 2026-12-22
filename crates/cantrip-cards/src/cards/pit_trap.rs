use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{2}").and(TAP).and(SACRIFICE_THIS),
                effects::destroy_first_target_no_regen,
                "{2}, {T}, Sacrifice this artifact: Destroy target attacking creature without flying. It can't be regenerated.",
            )
            .targets(&[targets::ATTACKING_CREATURE_WITHOUT_FLYING]),
    ],
    ..oracle::PIT_TRAP
};
