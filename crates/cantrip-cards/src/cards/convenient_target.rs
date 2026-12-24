use cantrip_api::*;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, attach::suspect_enchanted_creature, "When this Aura enters, suspect enchanted creature."),
        // It functions only in its owner's graveyard (CR 113.6m).
        ability(cost("{2}{R}"), effects::return_this_to_hand, "{2}{R}: Return this card from your graveyard to your hand.").from(ZoneKind::Graveyard),
    ],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1.")],
    enchant: Some(targets::CREATURE),
    ..oracle::CONVENIENT_TARGET
};
