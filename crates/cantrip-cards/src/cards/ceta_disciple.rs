use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
        cost("{R}").and(TAP),
        effects::target_creature_gets::<2, 0>,
        "{R}, {T}: Target creature gets +2/+0 until end of turn.",
    ).targets(&[targets::CREATURE]),
        mana_ability(
            cost("{G}").and(TAP),
            add_any_color(1),
            "{G}, {T}: Add one mana of any color.",
        ),
    ],
    ..oracle::CETA_DISCIPLE
};
