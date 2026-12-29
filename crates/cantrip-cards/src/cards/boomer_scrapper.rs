use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "You lose 1 life and create a Junk token." (CR 119.3, 111.10t)
fn lose_and_create_junk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 1);
    tokens::create_by_rule(g, item.controller, &tokens::JUNK, 1, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            lose_and_create_junk,
            "Whenever this creature enters or attacks, you lose 1 life and create a Junk token.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::token_you_control_leaves),
            effects::plus_one_counter_on_this,
            "Whenever a token you control leaves the battlefield, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::BOOMER_SCRAPPER
};

pub static EXTRA: &[&CardDef] = &[&tokens::JUNK];
