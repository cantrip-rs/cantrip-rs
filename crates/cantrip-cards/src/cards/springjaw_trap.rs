use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{4}").and(SACRIFICE_THIS).and(TAP),
                effects::damage_first_target::<3>,
                "{4}, {T}, Sacrifice this artifact: It deals 3 damage to any target.",
            )
            .targets(&[targets::ANY]),
    ],
    ..oracle::SPRINGJAW_TRAP
};
