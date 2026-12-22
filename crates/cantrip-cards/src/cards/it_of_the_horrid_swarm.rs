use cantrip_api::*;
use cantrip_mechanics::{emerge, targets, tokens, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "When you cast this spell, create two 1/1 green Insect creature tokens." It resolves before the creature does, whatever
/// becomes of the spell (CR 601.2i, 603.3b), so the tokens come even if it is countered. The maker is `tokens::create_insects`.
pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{6}{G}"), targets::filters::creature, "Emerge {6}{G}")],
    abilities: &[triggered(CAST_THIS_SPELL, tokens::create_insects::<2>, "When you cast this spell, create two 1/1 green Insect creature tokens.")],
    ..oracle::IT_OF_THE_HORRID_SWARM
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT];
