use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, cast_from_your_graveyard, statics::plus_pt, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // "Enchanted creature gets +1/+1." (CR 613.4c): a single layer-7c effect, so nothing continues.
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1.")],
    // "You may cast this card from your graveyard by paying {2}{W} rather than paying its mana cost" (CR 601.2f, 118.9): its own
    // permission, with {2}{W} the one alternative cost of the cast in place of the mana cost.
    exile_casts: &[ExileCast {
        text: "Cast from your graveyard by paying {2}{W}",
        instead: Some(mana("{2}{W}")),
        ..cast_from_your_graveyard::PERMISSION
    }],
    ..oracle::RAFFINES_GUIDANCE
};
