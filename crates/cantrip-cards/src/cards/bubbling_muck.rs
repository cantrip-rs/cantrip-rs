use cantrip_api::*;
use cantrip_mechanics::{delayed, lands, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], delayed::this_turn_0),
    delayed: &[triggered(
        when_asked(EventMask::TAPPED, mana::a_player_taps_a_land_type_for_mana::<{ lands::sub(Subtype::Swamp) }>),
        mana::that_player_adds_an_additional::<{ Mana::B as u8 }>,
        "Until end of turn, whenever a player taps a Swamp for mana, that player adds an additional {B}.",
    )
    .mana_ability(TriggeredMana::One(Mana::B))],
    ..oracle::BUBBLING_MUCK
};
