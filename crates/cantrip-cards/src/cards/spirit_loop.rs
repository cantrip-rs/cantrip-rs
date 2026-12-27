use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[
        triggered(
            triggers::ENCHANTED_CREATURE_DEALS_DAMAGE,
            effects::gain_matched_damage_life,
            "Whenever enchanted creature deals damage, you gain that much life.",
        )
        .damage_amount()
        .sums_per_subject(),
        triggered(triggers::THIS_DIES, effects::return_what_it_became_to_hand, "When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
    ],
    ..oracle::SPIRIT_LOOP
};
