use cantrip_api::*;
use cantrip_mechanics::{commander, each_opponent_sacrifices_choices, triggers};
use cantrip_oracle as oracle;

/// "Each opponent sacrifices a creature of their choice. Each opponent who can't loses half their life, rounded up." (CR 701.21a, 101.4,
/// 107.1a, 119.3): the opponents choose and sacrifice together; then those who sacrificed nothing - no creature, or none they can be made
/// to sacrifice (CR 101.2) - lose the life together, each half of what they have by then.
fn edict_or_half_their_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = each_opponent_sacrifices_choices(g, item.controller, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))?;
    g.end_sentence();
    let losses: Vec<(PlayerId, i32)> = g
        .state()
        .opponents(item.controller)
        .filter(|&p| !sacrificed.iter().any(|&(who, _)| who == p))
        .map(|p| (p, (g.state().player(p).life.max(0) + 1) / 2))
        .collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], edict_or_half_their_life),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        commander::copy_this_spell_for_each_time_cast::<false>,
        "When you cast this spell, copy it for each time you've cast your commander from the command zone this game.",
    )],
    ..oracle::SKULL_STORM
};
