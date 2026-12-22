use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{1}{G}"), "Echo {1}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        ability(cost("{1}{G}"), regenerate::this_effect, "{1}{G}: Regenerate this creature."),
    ],
    ..oracle::ALBINO_TROLL
};
