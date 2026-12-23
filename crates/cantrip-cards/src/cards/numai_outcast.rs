use cantrip_api::*;
use cantrip_mechanics::{bushido, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<2>("Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)"),
        ability(cost("{B}").and(life(5)), regenerate::this_effect, "{B}, Pay 5 life: Regenerate this creature."),
    ],
    ..oracle::NUMAI_OUTCAST
};
