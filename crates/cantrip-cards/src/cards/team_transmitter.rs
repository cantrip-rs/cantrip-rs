use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Hero you control enters, you gain 1 life." (CR 603.6a) "{T}: Add one mana of any color."
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Hero) }>),
            effects::gain_one_life,
            "Whenever a Hero you control enters, you gain 1 life.",
        ),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::TEAM_TRANSMITTER
};
