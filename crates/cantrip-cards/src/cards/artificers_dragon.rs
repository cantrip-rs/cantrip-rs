use cantrip_api::*;
use cantrip_mechanics::{effects, unearth};
use cantrip_oracle as oracle;

/// "Artifact creatures you control get +1/+0 until end of turn" (CR 611.2c): the artifact creatures this ability's controller
/// controls as it resolves. Creatures that become artifacts later are not changed.
fn artifact_creatures_you_control_get(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::pump_creatures_where(g, item.object, |q, id| q.controller(id) == you && q.chars(id).is(CardType::Artifact), 1, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}"), artifact_creatures_you_control_get, "{R}: Artifact creatures you control get +1/+0 until end of turn."),
        unearth::ability(mana("{3}{R}{R}"), "Unearth {3}{R}{R}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::ARTIFICERS_DRAGON
};
