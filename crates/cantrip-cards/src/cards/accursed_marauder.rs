use cantrip_api::*;
use cantrip_mechanics::{each_player_sacrifices, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

fn nontoken_creature(q: &dyn Query, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && !q.obj(id).token
}

/// "When this creature enters, each player sacrifices a nontoken creature of their choice" (CR 701.21a, 101.4): the Marauder is on
/// the battlefield as this resolves, so its controller may sacrifice it (and must, with no other nontoken creature); every
/// player chooses in turn order from the board as it is, and the chosen creatures are sacrificed together.
fn each_player_sacrifices_a_nontoken_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_sacrifices(g, item.object, 1, nontoken_creature)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        each_player_sacrifices_a_nontoken_creature,
        "When this creature enters, each player sacrifices a nontoken creature of their choice.",
    )],
    ..oracle::ACCURSED_MARAUDER
};
