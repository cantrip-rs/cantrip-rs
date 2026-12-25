use cantrip_api::*;
use cantrip_mechanics::{afflict, choose, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        afflict::trigger::<4>("Afflict 4 (Whenever this creature becomes blocked, defending player loses 4 life.)"),
        triggered(
            when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
            choose::may_cast_instant_or_sorcery_from_hand_free,
            "Whenever this creature attacks and isn't blocked, you may cast an instant or sorcery spell from your hand without paying its mana cost.",
        ),
    ],
    ..oracle::WILDFIRE_ETERNAL
};
