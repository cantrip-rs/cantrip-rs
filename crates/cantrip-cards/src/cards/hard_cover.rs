use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // The enchanted creature's own ability: its controller activates it and draws, and the {T} is that creature's (CR 602.2, 113.8).
    delayed: &[ability(TAP, effects::loot, "{T}: Draw a card, then discard a card.")],
    statics: &[
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::grant_delayed_ability,
            "Enchanted creature gets +0/+2 and has \"{T}: Draw a card, then discard a card.\"",
        ),
        static_ability(
            Layer::PtModify,
            attach::attached_object,
            statics::plus_pt::<0, 2>,
            "Enchanted creature gets +0/+2 and has \"{T}: Draw a card, then discard a card.\"",
        )
        .continues(),
    ],
    ..oracle::HARD_COVER
};
