use cantrip_api::*;
use cantrip_mechanics::chosen_type::{creatures_you_control_of_chosen_type, enters_choosing_a_creature_type};
use cantrip_mechanics::history::entered_this_turn;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_oracle as oracle;

/// "For each token you control of the chosen type that entered this turn, create a token that's a copy of it." (CR 707.2,
/// 608.2h, 603.6a): the tokens are found once, as the ability resolves, so the copies are not copied; they are created
/// together, each with the copiable values of its token.
fn copy_the_new_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(chosen) = g.state().chosen_subtype(g.linked(item)) else { return Ok(()) };
    let you = item.controller;
    let tokens: Vec<ObjectId> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&t| g.obj(t).token && g.chars(t).has_subtype(chosen) && entered_this_turn(g.history(), t))
        .collect();
    let copies: Vec<(Copiable, PlayerId)> = tokens.iter().map(|&t| (g.copiable_values(t), you)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    statics: &[static_ability(Layer::PtModify, creatures_you_control_of_chosen_type, plus_pt::<1, 0>, "Creatures you control of the chosen type get +1/+0.")],
    abilities: &[triggered(
        YOUR_END_STEP,
        copy_the_new_tokens,
        "At the beginning of your end step, for each token you control of the chosen type that entered this turn, create a token that's a copy of it.",
    )],
    ..oracle::RENEWED_SOLIDARITY
};
