use cantrip_api::*;
use cantrip_mechanics::statics::{have_flying, your_creatures};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Other enchantment creatures you control" (CR 613.1f), judged on what the earlier layers made the object.
fn other_enchantment_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source && your_creatures(q, source, affected, so_far) && so_far.is(CardType::Enchantment)
}

/// "Whenever you attack a player, create a 1/1 white Glimmer enchantment creature token that's tapped and attacking that player"
/// (CR 508.4): once for each player attacked (ruling); the token attacks that player and no other.
fn create_a_glimmer_attacking_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let id = g.card_id(&tokens::GLIMMER);
    g.create_tokens_attacking_each(id, item.controller, true, &[EntersAttacking::exactly(Target::Player(player))])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_enchantment_creatures_you_control, have_flying, "Other enchantment creatures you control have flying.")],
    abilities: &[triggered(
        triggers::YOU_ATTACK_A_PLAYER,
        create_a_glimmer_attacking_that_player,
        "Whenever you attack a player, create a 1/1 white Glimmer enchantment creature token that's tapped and attacking that player.",
    )],
    ..oracle::SOARING_LIGHTBRINGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GLIMMER];
