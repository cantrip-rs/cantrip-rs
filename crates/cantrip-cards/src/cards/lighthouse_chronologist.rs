use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::base_pt;
use cantrip_mechanics::{triggers, your_turn};
use cantrip_oracle as oracle;

/// "take an extra turn after this one" (CR 500.7): the controller of the ability takes one more turn.
fn extra_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_extra_turns(item.controller, 1);
    Ok(())
}

/// "if it's not your turn" (CR 603.4): checked as the end step begins and again as the ability resolves.
fn not_your_turn(q: &dyn Query, asker: &Asker) -> bool {
    !your_turn(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        level_up::ability(mana("{U}"), "Level up {U}"),
        triggered(
            triggers::EACH_END_STEP,
            extra_turn,
            "At the beginning of each end step, if it's not your turn, take an extra turn after this one.",
        )
        .only_if(level_up::band_condition::<7, { i32::MAX }>)
        .condition(not_your_turn),
    ],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<4, 6>, base_pt::<2, 4>, "LEVEL 4-6: 2/4"),
        static_ability(Layer::PtSet, level_up::this_in_band::<7, { i32::MAX }>, base_pt::<3, 5>, "LEVEL 7+: 3/5"),
    ],
    ..oracle::LIGHTHOUSE_CHRONOLOGIST
};
