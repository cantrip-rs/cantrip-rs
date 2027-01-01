use cantrip_api::*;
use cantrip_mechanics::triggers::{CREATURE_AN_OPPONENT_CONTROLS_DIES, THIS_ENTERS};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

fn each_opponent_creates_a_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::each_opponent_creates(g, item, &tokens::HUMAN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, each_opponent_creates_a_human, "When this creature enters, each opponent creates a 1/1 white Human creature token."),
        triggered(
            CREATURE_AN_OPPONENT_CONTROLS_DIES,
            effects::plus_one_counter_on_this,
            "Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::SLAUGHTER_SPECIALIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];
