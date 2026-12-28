use cantrip_api::*;
use cantrip_mechanics::delayed;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, cantrip_mechanics::effects::draw_two_cards_and_lose_2_life, "I \u{2014} You draw two cards and you lose 2 life."),
        chapter(2, delayed::this_turn_0, "II \u{2014} Whenever a creature you control enters this turn, each opponent loses 1 life and you gain 1 life."),
        chapter(3, delayed::this_turn_0, "III \u{2014} Whenever a creature you control enters this turn, each opponent loses 1 life and you gain 1 life."),
    ],
    delayed: &[triggered(cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ENTERS, cantrip_mechanics::effects::each_opponent_loses_1_life_you_gain_1, "Whenever a creature you control enters this turn, each opponent loses 1 life and you gain 1 life.")],
    ..oracle::THUNDER_OF_UNITY
};
