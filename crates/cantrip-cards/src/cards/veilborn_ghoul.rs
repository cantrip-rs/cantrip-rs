use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[
        // "Whenever a Swamp you control enters, you may return this card from your graveyard to your hand." (CR 603.2, 113.6k)
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ sub(Subtype::Swamp) }>),
            effects::may_return_this_card_to_hand,
            "Whenever a Swamp you control enters, you may return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::VEILBORN_GHOUL
};
