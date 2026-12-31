use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target tapped creature. You gain 1 life for each creature you control with flying." (CR 115.1, 701.8a, 119.3). The life is
/// counted after the creature is destroyed, so it never counts the creature that was just destroyed.
fn destroy_and_gain_life_per_flier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    let mut fliers = 0;
    for id in g.permanents_of(item.controller) {
        if targets::has_flying_creature(g, id) {
            fliers += 1;
        }
    }
    g.gain_life(item.controller, fliers);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::TAPPED_CREATURE], destroy_and_gain_life_per_flier),
    ..oracle::AERIAL_ASSAULT
};
