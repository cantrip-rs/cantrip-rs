use cantrip_api::*;
use cantrip_mechanics::{combat, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create two 1/1 red Human creature tokens that are tapped and attacking." (CR 508.4): created together, their controller
/// choosing what each one attacks; they were never declared as attackers.
fn two_attacking_humans(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.card_id(&tokens::HUMAN_1_1_RED);
    combat::create_attacking_of_your_choice(g, item.controller, item.object, human, 2, true)?;
    Ok(())
}

/// Melds with Hanweir Battlements into Hanweir, the Writhing Township (CR 713.1a): the content's `meld`, which the land's
/// ability carries out.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, two_attacking_humans, "Whenever this creature attacks, create two 1/1 red Human creature tokens that are tapped and attacking.")],
    meld: Some(Meld { with: "Hanweir Battlements", into: &super::hanweir_battlements::WRITHING_TOWNSHIP }),
    ..oracle::HANWEIR_GARRISON
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_1_1_RED];
