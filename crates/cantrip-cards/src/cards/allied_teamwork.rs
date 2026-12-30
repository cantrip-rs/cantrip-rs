use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, statics::your_of_subtype::<{ lands::sub(Subtype::Ally) }>, statics::plus_pt::<1, 1>, "Allies you control get +1/+1.")],
    abilities: &[triggered(triggers::THIS_ENTERS, tokens::create_an_ally, "When this enchantment enters, create a 1/1 white Ally creature token.")],
    ..oracle::ALLIED_TEAMWORK
};

pub static EXTRA: &[&CardDef] = &[&tokens::ALLY];
