use cantrip_api::*;
use cantrip_mechanics::{choose, players, select};
use cantrip_oracle as oracle;

/// A creature `player` controls, of their choice (CR 608.2d); none when they control none.
fn a_creature_they_control(g: &mut dyn Game, player: PlayerId, source: ObjectId, purpose: Purpose) -> Result<Option<ObjectId>, Suspend> {
    let creatures = choose::creatures_of(g, player);
    Ok(choose::select(g, player, source, purpose, creatures, select::cards(select::exactly(1)))?.first().copied())
}

/// "For each player, choose friend or foe. Each friend creates a token that's a copy of a creature they control. Each foe returns a
/// creature they control to its owner's hand." (CR 101.4, 608.2d, 707.2): the caster names the friends, and everybody else is a foe; no
/// player is targeted. The friends choose in turn order and their tokens are created at once; then the foes choose in turn order, and
/// the creatures return at once.
fn friends_copy_and_foes_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everybody: Vec<PlayerId> = g.state().apnap().collect();
    let named = choose::any_number_of_targets(
        g,
        item.controller,
        item.object,
        everybody.iter().map(|&p| Target::Player(p)).collect(),
        "friends (every other player is a foe)",
    )?;
    let (friends, foes): (Vec<PlayerId>, Vec<PlayerId>) = everybody.into_iter().partition(|&p| named.contains(&Target::Player(p)));
    let mut copies: Vec<(Copiable, PlayerId)> = Vec::new();
    players::each_in_turn(g, &friends, |g, player| {
        if let Some(creature) = a_creature_they_control(g, player, item.object, Purpose::CopyWhich)? {
            copies.push((g.copiable_values(creature), player));
        }
        Ok(())
    })?;
    g.create_token_copies_together(&copies)?;
    g.end_sentence();
    let mut returned: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &foes, |g, player| {
        returned.extend(a_creature_they_control(g, player, item.object, Purpose::ReturnToHand)?);
        Ok(())
    })?;
    g.return_to_hand(&returned);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], friends_copy_and_foes_return), ..oracle::ZNDRSPLTS_JUDGMENT };
