use cantrip_api::*;
use cantrip_mechanics::{morph, redirection, targets, triggers};
use cantrip_oracle as oracle;

/// All damage to this creature is dealt to the target (CR 614.9); with itself as the target it is dealt where it would have been.
fn give_it_all(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    redirection::this_turn(g, item, 0, item.object, Target::Object(item.object), Target::Object(creature));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{W}{W}")), "Morph {3}{W}{W}")],
    abilities: &[triggered(triggers::THIS_TURNED_FACE_UP, give_it_all,
        "When this creature is turned face up, all damage that would be dealt to it this turn is dealt to target creature instead.")
        .targets(&[targets::CREATURE])],
    granted_replacements: &[redirection::all_damage(redirection::to_whom_it_names,
        "all damage that would be dealt to it this turn is dealt to target creature instead.")],
    ..oracle::KARONAS_ZEALOT
};
