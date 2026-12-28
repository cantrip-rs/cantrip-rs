use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, cast_from_your_graveyard, lands, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // "Enchanted creature gets +3/+1, has flying, and is a Demon in addition to its other types." (CR 205.1b, 613.6).
    statics: &[
        static_ability(Layer::Type, attached_object, statics::also_a::<{ lands::sub(Subtype::Demon) }>, "Enchanted creature gets +3/+1, has flying, and is a Demon in addition to its other types."),
        static_ability(Layer::Ability, attached_object, statics::have_flying, "Enchanted creature gets +3/+1, has flying, and is a Demon in addition to its other types.").continues(),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<3, 1>, "Enchanted creature gets +3/+1, has flying, and is a Demon in addition to its other types.").continues(),
    ],
    // "You may cast this card from your graveyard by paying 3 life and discarding a card in addition to paying its other costs"
    // (CR 113.6e, 601.3, 118.8, 601.2f): its own permission, at the time an Aura may be cast (the ruling).
    exile_casts: &[ExileCast {
        text: "Cast from your graveyard by paying 3 life and discarding a card",
        additional: life(3).and(discard_cards(1)),
        ..cast_from_your_graveyard::PERMISSION
    }],
    ..oracle::DEMONIC_EMBRACE
};
