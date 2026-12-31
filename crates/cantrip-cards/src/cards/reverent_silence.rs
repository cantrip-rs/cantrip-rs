use cantrip_api::*;
use cantrip_mechanics::{effects, lands::sub, opponent_gains_life::EACH_OTHER_PLAYER_GAINS_LIFE, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "If you control a Forest, rather than pay this spell's mana cost, you may have each other player gain 6 life." (CR 118.9)
    ways: &[way(part(&EACH_OTHER_PLAYER_GAINS_LIFE, 6), ZoneKind::Hand, "Have each other player gain 6 life")
        .condition(statics::you_control_a::<{ sub(Subtype::Forest) }>)],
    // "Destroy all enchantments." (CR 701.8a)
    spell: spell(&[], effects::destroy_all_of_type::<{ CardType::Enchantment as u8 }>),
    ..oracle::REVERENT_SILENCE
};
