use cantrip_api::*;
use cantrip_mechanics::graveyards::each_player_puts_a_creature_card_onto_the_battlefield;
use cantrip_mechanics::{spent, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            |g, item| each_player_puts_a_creature_card_onto_the_battlefield(g, item.object, |q, card| q.mana_value(card) <= 3),
            "When this creature enters, each player puts a creature card with mana value 3 or less from their graveyard onto the battlefield.",
        ),
        triggered(
            THIS_ENTERS,
            spent::sacrifice_this_unless_spent::<{ Mana::R as u8 }>,
            "When this creature enters, sacrifice it unless {R} was spent to cast it.",
        ),
    ],
    ..oracle::CRYPT_CHAMPION
};
