use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, create a 1/1 white Bird creature token with flying that's tapped and attacking." (CR 508.4).
/// Its controller chooses what it attacks as it enters; the shared Bird token with flying is used.
fn create_an_attacking_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let bird = g.card_id(&tokens::BIRD);
    create_attacking_of_your_choice(g, item.controller, item.object, bird, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        create_an_attacking_bird,
        "Whenever this creature attacks, create a 1/1 white Bird creature token with flying that's tapped and attacking.",
    )],
    ..oracle::FALCONER_ADEPT
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
