use cantrip_api::*;
use cantrip_mechanics::{Animation, animate, lands, replicate, targets};
use cantrip_oracle as oracle;

/// "Target Mountain becomes a 3/1 creature. It's still a land." (CR 205.1b, 611.2a): it keeps its types, subtypes and colors, gains
/// Creature with no creature type, and stays one for as long as it is on the battlefield (the ruling).
fn becomes_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = Animation {
        power: 3,
        toughness: 1,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::NONE,
        ability: None,
    };
    animate(g, item.object, land, &creature, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Mountain) }>)], becomes_a_creature),
    kicker: multikicker(mana("{1}{R}")),
    abilities: &[replicate::trigger("Replicate {1}{R} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::SIEGE_OF_TOWERS
};
