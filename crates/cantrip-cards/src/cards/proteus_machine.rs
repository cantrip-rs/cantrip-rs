use cantrip_api::*;
use cantrip_mechanics::{chosen_type, morph, triggers};
use cantrip_oracle as oracle;

/// "It becomes the creature type of your choice. (This effect lasts indefinitely.)" (CR 205.1a, 608.2d, 611.2a): the type replaces its
/// creature types, not its card types.
fn becomes_a_creature_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    g.add_effect(item.object, item.object, EffectKind::SetCreatureType(chosen), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{0}")), "Morph {0}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        becomes_a_creature_type,
        "When this creature is turned face up, it becomes the creature type of your choice. (This effect lasts indefinitely.)",
    )],
    ..oracle::PROTEUS_MACHINE
};
