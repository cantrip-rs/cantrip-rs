use cantrip_api::*;
use cantrip_mechanics::history::you_gained_life_this_turn;
use cantrip_mechanics::triggers::{THIS_ENTERS, YOUR_END_STEP};
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Return up to one target creature card ... from your graveyard to the battlefield."
fn reanimate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = targets::object(g, item, 0) {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_pest_that_gains_life_on_attack,"When Moseo enters, create a 1/1 black and green Pest creature token with \"Whenever this token attacks, you gain 1 life.\""),
        triggered(YOUR_END_STEP, reanimate, "Infusion \u{2014} At the beginning of your end step, if you gained life this turn, return up to one target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of life you gained this turn.")
            .targets(&[up_to_one(targets::creature_card_in_your_graveyard_up_to_life_gained_this_turn)])
            .condition(you_gained_life_this_turn),
    ],
    ..oracle::MOSEO_VEINS_NEW_DEAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::PEST_THAT_GAINS_LIFE_ON_ATTACK];
