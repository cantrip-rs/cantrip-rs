use cantrip_api::*;
use cantrip_mechanics::{effects, raid, tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/4 white Bird with flying that Wingmate Roc's raid makes; no printed Bird token is that size.
pub static BIRD_3_4_FLYING: CardDef = CardDef {
    power: Some(3),
    toughness: Some(4),
    ..tokens::BIRD
};

pub static EXTRA: &[&CardDef] = &[&BIRD_3_4_FLYING];

fn create_a_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BIRD_3_4_FLYING, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        raid::enters(
            create_a_bird,
            "Raid \u{2014} When this creature enters, if you attacked this turn, create a 3/4 white Bird creature token with flying.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            effects::gain_life_for_each_attacking_creature,
            "Whenever this creature attacks, you gain 1 life for each attacking creature.",
        ),
    ],
    ..oracle::WINGMATE_ROC
};
