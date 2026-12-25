use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 2), "When this enchantment enters, draw two cards."),
        triggered(
            triggers::EACH_OPPONENTS_DRAW_STEP,
            effects::that_player_draws_an_additional_card,
            "At the beginning of each other player's draw step, that player draws an additional card.",
        ),
        triggered(triggers::YOUR_DRAW_STEP, |g, item| effects::draw(g, item, 2), "At the beginning of your draw step, draw two additional cards."),
    ],
    ..oracle::WELL_OF_IDEAS
};
