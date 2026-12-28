use cantrip_api::*;
use cantrip_mechanics::{delayed, lands, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], delayed::this_turn_0),
    delayed: &[triggered(
        when_asked(EventMask::TAPPED, mana::a_player_taps_a_land_type_for_mana::<{ lands::sub(Subtype::Island) }>),
        mana::that_player_adds_an_additional::<{ Mana::U as u8 }>,
        "Until end of turn, whenever a player taps an Island for mana, that player adds an additional {U}.",
    )
    .mana_ability(TriggeredMana::One(Mana::U))],
    ..oracle::HIGH_TIDE
};
