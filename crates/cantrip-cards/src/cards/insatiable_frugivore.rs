use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

static EXILE: Question = Question::new("ExileFromGraveyard", "exile three cards from your graveyard to repeat the process?", "", "Exile three", "Stop");

/// "Create a Food token, then you may exile three cards from your graveyard. If you do, repeat this process." (CR 111.10b,
/// 118.12, 608.2c): repeated within this one resolution until it is declined or the graveyard holds fewer than three cards,
/// so what triggers on the way waits (the rulings, 2024-07-26).
fn make_food_and_repeat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    loop {
        tokens::create_food(g, item.controller)?;
        g.end_sentence();
        if !g.may_pay(g.item_asker(item, item.controller), item.object, exile_from_graveyard(3), &EXILE)? {
            return Ok(());
        }
        g.end_sentence();
    }
}

/// "Creatures you control get +X/+0 and gain menace until end of turn." (CR 107.3a, 611.2c): X the Foods sacrificed, 0
/// included, when they only gain menace (the ruling, 2024-07-26).
fn creatures_get_x_and_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for creature in effects::pump_creatures_you_control(g, item, item.x as i32, 0) {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Menace);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            make_food_and_repeat,
            "When this creature enters, create a Food token, then you may exile three cards from your graveyard. If you do, repeat this process.",
        ),
        ability(
            cost("{3}{B}").and(measured(&pay::chosen::SACRIFICE, targets::filters::food)),
            creatures_get_x_and_menace,
            "{3}{B}, Sacrifice X Foods: Creatures you control get +X/+0 and gain menace until end of turn.",
        ),
    ],
    ..oracle::INSATIABLE_FRUGIVORE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
