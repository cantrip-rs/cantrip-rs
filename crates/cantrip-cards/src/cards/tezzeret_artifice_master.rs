use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, library, tokens, triggers};
use cantrip_oracle as oracle;

/// "Draw a card. If you control three or more artifacts, draw two cards instead." (CR 614.1a, 608.2c): one draw or the other, the
/// artifacts counted as the ability resolves.
fn draw_one_or_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = if artifacts_you_control(g, item.controller) >= 3 { 2 } else { 1 };
    g.draw(item.controller, cards);
    Ok(())
}

/// −9's emblem (CR 114.1).
pub static EMBLEM: CardDef = CardDef {
    name: "Tezzeret, Artifice Master emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        library::search_for_a_permanent_card_to_battlefield,
        "At the beginning of your end step, search your library for a permanent card, put it onto the battlefield, then shuffle.",
    )],
    text: "At the beginning of your end step, search your library for a permanent card, put it onto the battlefield, then shuffle.",
    ..CardDef::BLANK
};

fn get_the_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), tokens::create_a_thopter, "+1: Create a 1/1 colorless Thopter artifact creature token with flying."),
        ability(loyalty(0), draw_one_or_two, "0: Draw a card. If you control three or more artifacts, draw two cards instead."),
        ability(
            loyalty(-9),
            get_the_emblem,
            "\u{2212}9: You get an emblem with \"At the beginning of your end step, search your library for a permanent card, put it onto the battlefield, then shuffle.\"",
        ),
    ],
    ..oracle::TEZZERET_ARTIFICE_MASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER, &EMBLEM];
