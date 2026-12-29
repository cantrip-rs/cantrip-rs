use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Scry 2, then you get {E}{E}.": the effect of the enters trigger and of the sacrifice ability alike.
fn scry_two_then_get_two_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 2)?;
    g.end_sentence();
    effects::you_get_energy::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            scry_two_then_get_two_energy,
            "When this artifact enters, scry 2, then you get {E}{E}. (You get two energy counters. To scry 2, look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)",
        ),
        ability(
            cost("{2}{U}").and(SACRIFICE_THIS),
            scry_two_then_get_two_energy,
            "{2}{U}, Sacrifice this artifact: Scry 2, then you get {E}{E}.",
        ),
    ],
    ..oracle::GLASSBLOWERS_PUZZLEKNOT
};
