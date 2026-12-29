use cantrip_api::*;
use cantrip_mechanics::{chosen_type, morph};
use cantrip_oracle as oracle;

/// "This creature becomes the creature type of your choice until end of turn" (CR 205.1a, 608.2d, 611.2a): its controller chooses as the
/// ability resolves, and the type replaces the creature types it has.
fn becomes_the_creature_type_of_your_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    g.add_effect(item.object, item.object, EffectKind::SetCreatureType(chosen), Duration::EndOfTurn);
    Ok(())
}

/// Morph {1}{U} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{U}")), "Morph {1}{U}")],
    abilities: &[ability(
        cost("{1}"),
        becomes_the_creature_type_of_your_choice,
        "{1}: This creature becomes the creature type of your choice until end of turn.",
    )],
    ..oracle::MISTFORM_SEASWIFT
};
