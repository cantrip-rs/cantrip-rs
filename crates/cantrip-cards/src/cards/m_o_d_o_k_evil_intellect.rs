use cantrip_api::*;
use cantrip_mechanics::{sacrifice_one_of, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you draw your second card each turn, target opponent sacrifices a nontoken creature of their choice." (CR 121.2,
/// 701.21a): the opponent chooses among their nontoken creatures (CR 111.1) when they control more than one, and has the
/// only one taken without a choice when they control one. Nothing is sacrificed when they control none.
fn target_opponent_sacrifices_a_nontoken_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let eligible: Vec<ObjectId> =
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && !g.obj(id).token).collect();
    sacrifice_one_of(g, player, item.object, 1, eligible).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DRAW_YOUR_SECOND_CARD,
        target_opponent_sacrifices_a_nontoken_creature,
        "Whenever you draw your second card each turn, target opponent sacrifices a nontoken creature of their choice.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::M_O_D_O_K_EVIL_INTELLECT
};
