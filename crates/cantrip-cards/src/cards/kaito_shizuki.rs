use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, history, library, select, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 blue Ninja creature token with "This token can't be blocked." (CR 111.4, 509.1b).
pub static NINJA: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::CantBeBlocked]),
    text: "This token can't be blocked.",
    ..token!(Ninja)
};

/// "Draw a card. Then discard a card unless you attacked this turn." You attacked if you declared a creature as an attacker
/// (CR 508.1).
fn draw_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 1);
    if history::creatures_attacked_with(g, you) == 0 {
        discard_chosen(g, you, item.object, 1)?;
    }
    Ok(())
}

fn create_ninja(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &NINJA, 1)?;
    Ok(())
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

// --- The emblem ---------------------------------------------------------------------------------------------------

fn blue_or_black(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let words = q.words(choice.source);
    let (blue, black) = (words.color(Color::Blue), words.color(Color::Black));
    Verdict::each(choice, |card| {
        let colors = q.chars(card).colors;
        colors.has(blue) || colors.has(black)
    })
}

/// "A blue or black creature card", which may be left unfound (CR 701.23b).
const BLUE_OR_BLACK_CREATURE: Selection =
    Selection::of(select::up_to(1), &[select::CREATURE, select::part(&(blue_or_black as SelectFn), 0, "")]).called("blue or black creature");

fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, BLUE_OR_BLACK_CREATURE, false)?;
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Kaito Shizuki emblem",
    has_cost: false,
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        search,
        "Whenever a creature you control deals combat damage to a player, search your library for a blue or black creature card, put it onto the battlefield, then shuffle.",
    )],
    text: "Whenever a creature you control deals combat damage to a player, search your library for a blue or black creature card, put it onto the battlefield, then shuffle.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            effects::this_phases_out,
            "At the beginning of your end step, if Kaito entered this turn, he phases out.",
        )
        .condition(|q, asker| history::entered_this_turn(q.history(), asker.source)),
        ability(loyalty(1), draw_then_discard, "+1: Draw a card. Then discard a card unless you attacked this turn."),
        ability(loyalty(-2), create_ninja, "\u{2212}2: Create a 1/1 blue Ninja creature token with \"This token can't be blocked.\""),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"Whenever a creature you control deals combat damage to a player, search your library for a blue or black creature card, put it onto the battlefield, then shuffle.\"",
        ),
    ],
    ..oracle::KAITO_SHIZUKI
};

pub static EXTRA: &[&CardDef] = &[&NINJA, &EMBLEM];
