use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

const KHANS: u8 = 0;
const DRAGONS: u8 = 1;

/// "As this enchantment enters, choose Khans or Dragons." (CR 614.12a, 607.2f)
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)
}

/// "• Khans \u{2014} At the beginning of your upkeep, ..." (CR 503.1a, 607.2f), only while Khans was chosen.
fn khans_upkeep(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(KHANS)).then(|| triggers::your_upkeep(q, me, event)).flatten()
}

/// "• Dragons \u{2014} At the beginning of your upkeep, ...", only while Dragons was chosen.
fn dragons_upkeep(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(DRAGONS)).then(|| triggers::your_upkeep(q, me, event)).flatten()
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["Khans", "Dragons"],
    abilities: &[
        triggered(
            when_asked(EventMask::STEP_BEGAN, khans_upkeep),
            effects::return_first_target_to_hand,
            "Khans \u{2014} At the beginning of your upkeep, return target creature card from your graveyard to your hand.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        triggered(
            when_asked(EventMask::STEP_BEGAN, dragons_upkeep),
            effects::each_opponent_loses_life_you_gain_life::<2>,
            "Dragons \u{2014} At the beginning of your upkeep, each opponent loses 2 life and you gain 2 life.",
        ),
    ],
    ..oracle::PALACE_SIEGE
};
