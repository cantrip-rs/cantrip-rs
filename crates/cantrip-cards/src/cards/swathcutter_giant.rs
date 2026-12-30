use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_damages_each_creature_defending_player_controls::<1>,
        "Whenever this creature attacks, it deals 1 damage to each creature defending player controls.",
    )],
    ..oracle::SWATHCUTTER_GIANT
};
