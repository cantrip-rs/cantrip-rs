use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You gain 3 life and get {E}{E}{E}.": the effect of the enters trigger and of the sacrifice ability alike.
fn gain_three_life_and_get_three_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 3);
    effects::you_get_energy::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            gain_three_life_and_get_three_energy,
            "When this artifact enters, you gain 3 life and get {E}{E}{E} (three energy counters).",
        ),
        ability(
            cost("{2}{G}").and(SACRIFICE_THIS),
            gain_three_life_and_get_three_energy,
            "{2}{G}, Sacrifice this artifact: You gain 3 life and get {E}{E}{E}.",
        ),
    ],
    ..oracle::WOODWEAVERS_PUZZLEKNOT
};
