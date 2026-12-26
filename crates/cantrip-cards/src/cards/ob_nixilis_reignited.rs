use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

fn lose_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 2);
    Ok(())
}

/// The emblem (CR 114.2): "Whenever a player draws a card, you lose 2 life." It triggers for each card any player draws (CR
/// 121.2), and "you" is the opponent who has it.
pub static EMBLEM: CardDef = CardDef {
    name: "Ob Nixilis Reignited emblem",
    has_cost: false,
    abilities: &[triggered(triggers::A_PLAYER_DRAWS_A_CARD, lose_2_life, "Whenever a player draws a card, you lose 2 life.")],
    text: "Whenever a player draws a card, you lose 2 life.",
    ..CardDef::BLANK
};

/// "−8: Target opponent gets an emblem ...": that opponent owns and controls it (CR 114.2, the ruling).
fn minus_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create_emblem(g, opponent, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::draw_a_card_and_lose_1_life, "+1: You draw a card and you lose 1 life."),
        ability(loyalty(-3), effects::destroy_first_target, "\u{2212}3: Destroy target creature.").targets(&[targets::CREATURE]),
        ability(loyalty(-8), minus_eight, "\u{2212}8: Target opponent gets an emblem with \"Whenever a player draws a card, you lose 2 life.\"")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::OB_NIXILIS_REIGNITED
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
