use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{B/G}"), regenerate::this_effect, "{1}{B/G}: Regenerate this creature."),
    ],
    ..oracle::ODIOUS_TROW
};
