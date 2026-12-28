use cantrip_api::*;
use cantrip_mechanics::{copy, effects, sacrifice_one_of, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player creates a 1/1 green Squirrel creature token." The player who creates it is the target (CR 701.7a).
fn target_player_creates_a_squirrel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, player, &tokens::SQUIRREL, 1)?;
    Ok(())
}

/// "Target opponent sacrifices a nontoken artifact of their choice." (CR 701.21a, 111.1)
fn target_opponent_sacrifices_a_nontoken_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let eligible: Vec<ObjectId> =
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Artifact) && !g.obj(id).token).collect();
    sacrifice_one_of(g, player, item.object, 1, eligible).map(drop)
}

/// Choose three; you may choose the same mode more than once (CR 700.2d).
static MODAL: ModalDef = modes(&[
    mode(effects::two_plus_one_counters_on_target, "Put two +1/+1 counters on target creature.").targets(&[targets::CREATURE]),
    mode(copy::create_token_copy_of_target, "Create a token that's a copy of target token you control.")
        .targets(&[targets::TOKEN_YOU_CONTROL]),
    mode(target_player_creates_a_squirrel, "Target player creates a 1/1 green Squirrel creature token.").targets(&[targets::PLAYER]),
    mode(target_opponent_sacrifices_a_nontoken_artifact, "Target opponent sacrifices a nontoken artifact of their choice.")
        .targets(&[targets::OPPONENT]),
])
.choose(3, 3)
.repeat();

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::ROOTCAST_APPRENTICESHIP };

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
