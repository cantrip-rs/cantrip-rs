use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_in_addition, CreatureForm};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}{G}"),
        |g, item| becomes_creature_in_addition(g, item, &CreatureForm::new(4, 3, &[Subtype::Centaur]), Duration::EndOfTurn),
        "{G}{G}: This enchantment becomes a 4/3 Centaur creature in addition to its other types until end of turn.",
    )],
    ..oracle::STILL_LIFE
};
