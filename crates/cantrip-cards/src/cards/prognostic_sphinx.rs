use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(
            discard_cards(1),
            effects::this_gains_hexproof_then_tap,
            "Discard a card: This creature gains hexproof until end of turn. Tap it.",
        ),
        triggered(THIS_ATTACKS, |g, item| effects::scry(g, item, 3), "Whenever this creature attacks, scry 3."),
    ],
    ..oracle::PROGNOSTIC_SPHINX
};
