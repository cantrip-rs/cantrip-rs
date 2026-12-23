use cantrip_api::*;
use cantrip_mechanics::attach::equipment_you_control_enters;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, exile_first_target_then_return_tapped, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ATTACKS, exile_first_target_then_return_tapped, "Whenever The Mighty Thor attacks, exile up to one target nontoken artifact or creature, then return that card to the battlefield tapped under its owner's control.")
            .targets(&[up_to_one(targets::nontoken_artifact_or_creature_filter)]),
        triggered(when(EventMask::ZONE_CHANGE, equipment_you_control_enters), |g, item| effects::draw(g, item, 1), "Whenever an Equipment you control enters, draw a card."),
    ],
    ..oracle::THE_MIGHTY_THOR_JANE_FOSTER
};
