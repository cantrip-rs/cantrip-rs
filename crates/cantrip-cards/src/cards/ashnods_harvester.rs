use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ATTACKS, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ATTACKS, effects::exile_first_target, "Whenever this creature attacks, exile target card from a graveyard.").targets(&[targets::CARD_IN_A_GRAVEYARD]),
        unearth::ability(mana("{1}{B}"), "Unearth {1}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::ASHNODS_HARVESTER
};
