use cantrip_api::*;
use cantrip_mechanics::{each_player_sacrifices, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each player sacrifices a creature or planeswalker of their choice" (CR 701.21a, 101.4): the
/// Disciple is on the battlefield as this resolves, so its controller may sacrifice it; every player chooses in turn order
/// from the board as it is, and the chosen permanents are sacrificed together.
fn each_player_sacrifices_a_creature_or_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_sacrifices(g, item.object, 1, |q, id| {
        let chars = q.chars(id);
        chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        each_player_sacrifices_a_creature_or_planeswalker,
        "When this creature enters, each player sacrifices a creature or planeswalker of their choice.",
    )],
    ..oracle::DEMONS_DISCIPLE
};
