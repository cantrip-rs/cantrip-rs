use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, targets, triggers};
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

/// "• Dragons \u{2014} Whenever a creature you control leaves the battlefield" (CR 603.10a), only while Dragons was chosen.
fn dragons_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(DRAGONS)).then(|| triggers::creature_you_control_leaves(q, me, event)).flatten()
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["Khans", "Dragons"],
    abilities: &[
        triggered(
            when_asked(EventMask::STEP_BEGAN, khans_upkeep),
            library::exile_top_card_play_this_turn,
            "Khans \u{2014} At the beginning of your upkeep, exile the top card of your library. Until end of turn, you may play that card.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, dragons_leaves),
            effects::damage_first_target::<1>,
            "Dragons \u{2014} Whenever a creature you control leaves the battlefield, this enchantment deals 1 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::OUTPOST_SIEGE
};
