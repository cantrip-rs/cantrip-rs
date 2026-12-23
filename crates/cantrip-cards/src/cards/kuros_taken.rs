use cantrip_api::*;
use cantrip_mechanics::{bushido, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        ability(cost("{1}{B}"), regenerate::this_effect, "{1}{B}: Regenerate this creature."),
    ],
    ..oracle::KUROS_TAKEN
};
