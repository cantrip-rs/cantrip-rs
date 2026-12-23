use cantrip_api::*;
use cantrip_mechanics::{afterlife, attach::attached_object, bestow, statics, tokens};
use cantrip_oracle as oracle;

/// Bestow {2}{W} (CR 702.103).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::INDEBTED_SPIRIT);

pub static CARD: CardDef = CardDef {
    abilities: &[afterlife::trigger::<1>("Afterlife 1 (When this permanent is put into a graveyard from the battlefield, create a 1/1 white and black Spirit creature token with flying.)")],
    delayed: &[afterlife::trigger::<1>("Afterlife 1")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1."),
        static_ability(Layer::Ability, attached_object, statics::grant_delayed_ability, "Enchanted creature has afterlife 1."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{2}{W}"),
    ..oracle::INDEBTED_SPIRIT
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED, &tokens::WHITE_BLACK_FLYING_SPIRIT];
