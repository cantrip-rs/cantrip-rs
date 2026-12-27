use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_eldrazi_scions::<1>,
            "When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\"",
        ),
        ability(
            cost("{B}{G}").and(sacrifice(1, targets::filters::creature)),
            effects::target_creature_gets::<-2, -2>,
            "{B}{G}, Sacrifice a creature: Target creature gets -2/-2 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::BROOD_BUTCHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
