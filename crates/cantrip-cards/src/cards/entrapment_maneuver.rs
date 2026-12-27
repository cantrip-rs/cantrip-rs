use cantrip_api::*;
use cantrip_mechanics::{sacrifice_one_of, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player sacrifices an attacking creature of their choice. You create X 1/1 white Soldier creature tokens, where X is
/// that creature's toughness." (CR 701.21a, 608.2h): the target player chooses among their attacking creatures as this
/// resolves; X is the toughness the sacrificed creature had as it last existed on the battlefield, none below 0 (CR 107.1b),
/// and nothing if nothing was sacrificed.
fn sacrifice_attacker_for_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let attacking: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.is_attacking(id)).collect();
    let left = sacrifice_one_of(g, player, item.object, 1, attacking)?;
    let Some(&creature) = left.permanents().first() else { return Ok(()) };
    let toughness = i32::from(g.chars(creature).toughness.unwrap_or_default()).max(0) as u32;
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::SOLDIER, toughness)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], sacrifice_attacker_for_soldiers), ..oracle::ENTRAPMENT_MANEUVER };

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
