use cantrip_api::*;
use cantrip_mechanics::amass::amass_goblins;
use cantrip_mechanics::statics::{self, your_of_subtype};
use cantrip_mechanics::{lands, tokens, triggers::THIS_ENTERS_OR_ATTACKS};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS_OR_ATTACKS, amass_goblins::<3>, "Whenever Great Goblin enters or attacks, amass Goblins 3.")],
    statics: &[static_ability(
        Layer::Ability,
        your_of_subtype::<{ lands::sub(Subtype::Army) }>,
        statics::have_trample,
        "Armies you control have trample.",
    )],
    ..oracle::GREAT_GOBLIN_FOUL_HEARTED
};
