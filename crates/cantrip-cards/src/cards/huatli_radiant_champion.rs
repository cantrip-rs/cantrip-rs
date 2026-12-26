use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "+1: Put a loyalty counter on Huatli for each creature you control." Counted as it resolves (CR 608.2h), on top of the cost's one.
fn loyalty_for_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::loyalty_counter_on_this_for_each_creature_controlled_by(g, item, item.controller);
    Ok(())
}

static DRAW: Question = Question::new("Draw", "draw a card?", "", "Draw a card", "Don't draw");

fn may_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_draw(g, item.controller, item.object, 1, &DRAW)?;
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Huatli, Radiant Champion emblem",
    has_cost: false,
    text: "Whenever a creature you control enters, you may draw a card.",
    abilities: &[triggered(triggers::CREATURE_YOU_CONTROL_ENTERS, may_draw, "Whenever a creature you control enters, you may draw a card.")],
    ..CardDef::BLANK
};

/// "−8: You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), loyalty_for_each_creature, "+1: Put a loyalty counter on Huatli for each creature you control."),
        ability(
            loyalty(-1),
            effects::target_creature_gets_plus_x_x_for_creatures_you_control,
            "\u{2212}1: Target creature gets +X/+X until end of turn, where X is the number of creatures you control.",
        )
        .targets(&[targets::CREATURE]),
        ability(loyalty(-8), emblem, "\u{2212}8: You get an emblem with \"Whenever a creature you control enters, you may draw a card.\""),
    ],
    ..oracle::HUATLI_RADIANT_CHAMPION
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
