use cantrip_api::*;
use cantrip_mechanics::{copy, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "A 0/3 blue Crab creature token" (CR 111.4). Only Specimen Collector makes it.
static CRAB: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(3),
    ..token!(Crab)
};

/// "Create a 1/1 green Squirrel creature token and a 0/3 blue Crab creature token" (CR 111.1): both at once.
fn a_squirrel_and_a_crab(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tokens = [&tokens::SQUIRREL, &CRAB].map(|token| (g.card_id(token), item.controller));
    g.create_tokens_together(&tokens)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            a_squirrel_and_a_crab,
            "When this creature enters, create a 1/1 green Squirrel creature token and a 0/3 blue Crab creature token.",
        ),
        triggered(triggers::THIS_DIES, copy::create_token_copy_of_target, "When this creature dies, create a token that's a copy of target token you control.")
            .targets(&[targets::TOKEN_YOU_CONTROL]),
    ],
    ..oracle::SPECIMEN_COLLECTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL, &CRAB];
