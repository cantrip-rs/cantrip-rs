use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// Three "whenever you discard a [kind of] card" abilities (CR 701.9a, 603.2c), each card discarded judged as it is where it went: a
/// land creature card is both of the first two kinds. "Add {B}{B}" is no mana ability, the trigger being no mana's (CR 605.1b), but it
/// is mana the permanent could produce (CR 106.7).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DISCARD_A_CREATURE_CARD,
            tokens::create_zombies::<1>,
            "Whenever you discard a creature card, create a 2/2 black Zombie creature token.",
        ),
        triggered(
            triggers::YOU_DISCARD_A_LAND_CARD,
            effects::add_mana_of_kind::<{ Mana::B as u8 }, 2>,
            "Whenever you discard a land card, add {B}{B}.",
        )
        .produces_mana(),
        triggered(
            triggers::YOU_DISCARD_A_NONCREATURE_NONLAND_CARD,
            effects::draw_a_card,
            "Whenever you discard a noncreature, nonland card, draw a card.",
        ),
    ],
    ..oracle::BONE_MISER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
