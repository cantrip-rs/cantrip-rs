use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Hexproof (This creature can't be the target of spells or abilities your opponents control.)",
    ],
    abilities: &[
        ability(cost("{1}{G}"), regenerate::this_effect, "{1}{G}: Regenerate this creature."),
    ],
    ..oracle::TROLL_ASCETIC
};
