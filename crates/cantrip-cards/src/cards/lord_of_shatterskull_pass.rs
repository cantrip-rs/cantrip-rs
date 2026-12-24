use cantrip_api::*;
use cantrip_mechanics::effects::damage_each_creature_defending_player_controls;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::base_pt;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "It deals 6 damage to each creature defending player controls" (CR 120.3).
fn six_to_each_creature_defending_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_creature_defending_player_controls(g, item, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        level_up::ability(mana("{1}{R}"), "Level up {1}{R}"),
        triggered(
            THIS_ATTACKS,
            six_to_each_creature_defending_player_controls,
            "Whenever this creature attacks, it deals 6 damage to each creature defending player controls.",
        )
        .only_if(level_up::band_condition::<6, { i32::MAX }>),
    ],
    statics: &[static_ability(Layer::PtSet, level_up::this_in_band::<1, { i32::MAX }>, base_pt::<6, 6>, "LEVEL 1+: 6/6")],
    ..oracle::LORD_OF_SHATTERSKULL_PASS
};
