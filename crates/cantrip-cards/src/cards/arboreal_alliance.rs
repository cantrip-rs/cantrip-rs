use cantrip_api::*;
use cantrip_mechanics::{lands, populate, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, create an X/X green Treefolk creature token." X is the X this enchantment was cast with,
/// kept on it as it enters (CR 107.3m), and is 0 when it was put onto the battlefield without being cast. The token is green and
/// Treefolk in the words of this enchantment's text as it is (CR 612.2a, 612.4).
fn create_an_x_x_treefolk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x as i32;
    tokens::create_sized(g, item.object, item.controller, &tokens::TREEFOLK_X_X_GREEN, (x, x), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_an_x_x_treefolk,
            "When this enchantment enters, create an X/X green Treefolk creature token.",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Elf) }>),
            populate::populate,
            "Whenever you attack with one or more Elves, populate. (Create a token that's a copy of a creature token you control.)",
        )
        .once_per_batch(),
    ],
    ..oracle::ARBOREAL_ALLIANCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREEFOLK_X_X_GREEN];
