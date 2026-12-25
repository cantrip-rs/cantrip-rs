use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "That attacking player creates a tapped 1/1 black Fungus Zombie creature token named Cordyceps Infected that's attacking that
/// opponent" (CR 508.4): the attacking player is the active player (CR 506.2), who controls the token, and the opponent is the one
/// the declaration attacked. Further tokens a replacement effect makes attack that opponent too.
fn the_attacking_player_creates_an_infected(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let token = g.card_id(&tokens::CORDYCEPS_INFECTED);
    let attacking_player = g.state().turn.active;
    let opponent = PlayerId(item.data[1] as u8);
    g.create_tokens_attacking_each(token, attacking_player, true, &[EntersAttacking::exactly(Target::Player(opponent))])?;
    Ok(())
}

/// "Whenever a player attacks one of your opponents" (CR 508.1m, 603.2c): once for each opponent attacked, however many creatures
/// attack them; an attack on a planeswalker or a battle is no attack on the player. "Partner—Survivors" (CR 702.124) only lets a
/// deck have two commanders: it does nothing in play.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_one_of_your_opponents),
        the_attacking_player_creates_an_infected,
        "Distract the Horde — Whenever a player attacks one of your opponents, that attacking player creates a tapped 1/1 black Fungus Zombie creature token named Cordyceps Infected that's attacking that opponent.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::ELLIE_BRICK_MASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CORDYCEPS_INFECTED];
