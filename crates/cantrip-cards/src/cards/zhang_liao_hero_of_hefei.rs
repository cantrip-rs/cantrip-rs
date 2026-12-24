use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        effects::that_player_discards_a_card,
        "Whenever Zhang Liao deals damage to an opponent, that opponent discards a card.",
    )],
    ..oracle::ZHANG_LIAO_HERO_OF_HEFEI
};
