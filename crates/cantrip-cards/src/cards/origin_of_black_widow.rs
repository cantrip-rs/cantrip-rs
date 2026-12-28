use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

// The chapters are the shared one-liners: each opponent sacrifices one creature of their own choice (CR 701.21a), creatures you
// control gain deathtouch until end of turn (CR 611.2a, 702.2), and each opponent loses 1 life for each creature card in their own
// graveyard (CR 119.3, 404.1), the same helper One Ring to Rule Them All uses.
pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::each_opponent_sacrifices_creatures::<1>, "I \u{2014} Each opponent sacrifices a creature of their choice."),
        chapter(
            2,
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>,
            "II \u{2014} Creatures you control gain deathtouch until end of turn.",
        ),
        chapter(
            3,
            effects::each_opponent_loses_life_for_each_creature_card_in_their_graveyard,
            "III \u{2014} Each opponent loses 1 life for each creature card in their graveyard.",
        ),
    ],
    ..oracle::ORIGIN_OF_BLACK_WIDOW
};
