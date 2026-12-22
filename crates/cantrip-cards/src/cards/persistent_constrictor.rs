use cantrip_api::*;
use cantrip_mechanics::{effects, persist, targets, triggers::EACH_OPPONENTS_UPKEEP};
use cantrip_oracle as oracle;

/// "They lose 1 life and you put a -1/-1 counter on up to one target creature they control" (CR 119.3, 122.1): the opponent whose
/// upkeep it is, the subject. With no target chosen the life is still lost; with a target that has become illegal the ability does
/// not resolve (CR 608.2b).
fn they_lose_1_life_and_you_put_a_minus_one_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_loses_life::<1>(g, item)?;
    effects::minus_one_counters_on_target::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EACH_OPPONENTS_UPKEEP,
            they_lose_1_life_and_you_put_a_minus_one_counter,
            "At the beginning of each opponent's upkeep, they lose 1 life and you put a -1/-1 counter on up to one target creature they control.",
        )
        .targets(&[target(targets::creature_that_player_controls).optional()]),
        persist::trigger(
            "Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)",
        ),
    ],
    ..oracle::PERSISTENT_CONSTRICTOR
};
