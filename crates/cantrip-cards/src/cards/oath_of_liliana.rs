use cantrip_api::*;
use cantrip_mechanics::triggers::{EACH_END_STEP, THIS_ENTERS};
use cantrip_mechanics::{each_opponent_sacrifices, history, tokens};
use cantrip_oracle as oracle;

/// "When Oath of Liliana enters, each opponent sacrifices a creature of their choice." (CR 701.21a)
fn each_opponent_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            each_opponent_sacrifices_a_creature,
            "When Oath of Liliana enters, each opponent sacrifices a creature of their choice.",
        ),
        triggered(
            EACH_END_STEP,
            tokens::create_zombies::<1>,
            "At the beginning of each end step, if a planeswalker entered the battlefield under your control this turn, create a 2/2 black Zombie creature token.",
        )
        .condition(history::planeswalker_entered_under_your_control_this_turn),
    ],
    ..oracle::OATH_OF_LILIANA
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
