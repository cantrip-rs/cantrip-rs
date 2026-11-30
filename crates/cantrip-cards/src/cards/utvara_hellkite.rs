use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::you_attack_with_a_creature_of_subtype;
use cantrip_oracle as oracle;

/// "Create a 6/6 red Dragon creature token with flying" (CR 111.1, 701.7): one token under the ability's controller.
fn create_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DRAGON_6_6, 1)?;
    Ok(())
}

/// "Whenever a Dragon you control attacks, create a 6/6 red Dragon creature token with flying" (CR 508.1m, 603.2): each
/// attacking Dragon of its controller's, Utvara Hellkite included, triggers once; "Dragon" is read through the words of its
/// text (CR 612).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Dragon) }>),
        create_a_dragon,
        "Whenever a Dragon you control attacks, create a 6/6 red Dragon creature token with flying.",
    )],
    ..oracle::UTVARA_HELLKITE
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_6_6];
