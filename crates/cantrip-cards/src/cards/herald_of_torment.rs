use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, effects, statics, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// Bestow {3}{B}{B} (CR 702.103): as an Aura, the enchanted creature gets +3/+3 (CR 613.4c) and has flying (CR 613.1f).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::HERALD_OF_TORMENT);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, effects::you_lose_life::<1>, "At the beginning of your upkeep, you lose 1 life.")],
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<3, 3>, "Enchanted creature gets +3/+3."),
        static_ability(Layer::Ability, attach::attached_object, statics::have_flying, "Enchanted creature has flying."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{3}{B}{B}"),
    ..oracle::HERALD_OF_TORMENT
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
