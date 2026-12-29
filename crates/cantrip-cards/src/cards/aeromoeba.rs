use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Switch this creature's power and toughness until end of turn" (CR 613.4d): in layer 7d, after every other change to them, one made
/// later this turn included. Each switch is its own, so two put the numbers back.
fn switch_power_and_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::switch_power_toughness_this_turn(g, item.object, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        switch_power_and_toughness,
        "Discard a card: Switch this creature's power and toughness until end of turn.",
    )],
    ..oracle::AEROMOEBA
};
