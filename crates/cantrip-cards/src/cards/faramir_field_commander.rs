use cantrip_api::*;
use cantrip_mechanics::{effects, history, the_ring, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Human Soldier creature token" (CR 111.4).
fn create_a_human_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            |g, item| effects::draw(g, item, 1),
            "At the beginning of your end step, if a creature died under your control this turn, draw a card.",
        )
        .condition(history::a_creature_died_under_your_control_this_turn),
        triggered(
            the_ring::RING_TEMPTS_YOU_CHOOSING_ANOTHER,
            create_a_human_soldier,
            "Whenever the Ring tempts you, if you chose a creature other than Faramir as your Ring-bearer, create a 1/1 white Human Soldier creature token.",
        ),
    ],
    ..oracle::FARAMIR_FIELD_COMMANDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
