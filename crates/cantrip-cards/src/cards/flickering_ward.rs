use cantrip_api::*;
use cantrip_mechanics::{effects, mana::aura_enters_choosing_a_color, protection, targets};
use cantrip_oracle as oracle;

/// "As this Aura enters, choose a color." (CR 614.1c, 607.2d). "Enchanted creature has protection from the chosen color. This
/// effect doesn't remove this Aura." (CR 702.16n). "{W}: Return this Aura to its owner's hand."
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    enters: Some(aura_enters_choosing_a_color),
    statics: &[protection::enchanted_from_chosen_color_not_removing_this_aura(
        "Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.",
    )],
    abilities: &[ability(cost("{W}"), effects::return_this_to_hand, "{W}: Return this Aura to its owner's hand.")],
    ..oracle::FLICKERING_WARD
};
