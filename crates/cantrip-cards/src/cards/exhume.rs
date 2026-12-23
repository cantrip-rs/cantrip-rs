use cantrip_api::*;
use cantrip_mechanics::graveyards::each_player_puts_a_creature_card_onto_the_battlefield;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| each_player_puts_a_creature_card_onto_the_battlefield(g, item.object, |_, _| true)),
    ..oracle::EXHUME
};
