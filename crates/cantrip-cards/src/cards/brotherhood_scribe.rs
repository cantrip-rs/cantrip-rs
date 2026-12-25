use cantrip_api::*;
use cantrip_mechanics::{effects, metalcraft, triggers, your_turn};
use cantrip_oracle as oracle;

/// "You get {E}" (CR 122.1): one energy counter for the player who controls the Scribe.
fn get_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.change_energy(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP,
            get_energy,
            "Metalcraft — {T}: You get {E} (an energy counter). Activate only if you control three or more artifacts.",
        )
        .condition(metalcraft),
        triggered(
            triggers::YOU_GET_ENERGY,
            effects::creatures_you_control_get::<1, 1>,
            "Whenever you get one or more {E} during your turn, creatures you control get +1/+1 until end of turn.",
        )
        .condition(your_turn),
    ],
    ..oracle::BROTHERHOOD_SCRIBE
};
