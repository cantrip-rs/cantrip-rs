use cantrip_api::*;
use cantrip_mechanics::{library, targets, tokens};
use cantrip_oracle as oracle;

/// "Choose up to one target artifact, up to one target creature, and up to one target land. Untap the chosen permanents you control.
/// Tap the chosen permanents you don't control. You gain 2 life." (CR 608.2c, 608.2b): each is judged as this resolves; one permanent
/// may fill more than one slot.
fn slow_the_sunset(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (yours, others): (Vec<ObjectId>, Vec<ObjectId>) =
        targets::legal_objects(g, item).into_iter().partition(|&id| g.controller(id) == item.controller);
    g.untap_together(&yours);
    g.tap_together(&others);
    g.gain_life(item.controller, 2);
    Ok(())
}

/// "Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order."
fn look_at_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 3, (1, 1), false, |_| true, library::Rest::BottomChosen)?;
    Ok(())
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// "Untap all permanents you control during each opponent's untap step" (CR 502.3): in the untap step of an opponent and no one else.
fn permanents_you_control(q: &dyn Query, asker: &Asker, object: ObjectId) -> bool {
    q.controller(object) == asker.controller && q.state().opponents(asker.controller).any(|p| p == q.state().turn.active)
}

pub static EMBLEM: CardDef = CardDef {
    name: "Teferi, Who Slows the Sunset emblem",
    has_cost: false,
    untap_in_others_untap_steps: &[permanents_you_control],
    draws_in_opponents_draw_steps: 1,
    text: "Untap all permanents you control during each opponent's untap step.\nYou draw a card during each opponent's draw step.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            slow_the_sunset,
            "+1: Choose up to one target artifact, up to one target creature, and up to one target land. Untap the chosen permanents you control. Tap the chosen permanents you don't control. You gain 2 life.",
        )
        .targets(&[targets::ARTIFACT.optional(), targets::CREATURE.optional(), targets::LAND.optional()]),
        ability(
            loyalty(-2),
            look_at_three,
            "\u{2212}2: Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.",
        ),
        ability(
            loyalty(-7),
            emblem,
            "\u{2212}7: You get an emblem with \"Untap all permanents you control during each opponent's untap step\" and \"You draw a card during each opponent's draw step.\"",
        ),
    ],
    ..oracle::TEFERI_WHO_SLOWS_THE_SUNSET
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
