use cantrip_api::*;
use cantrip_mechanics::{discard_at_random, effects, targets};
use cantrip_oracle as oracle;

static TAKE_DAMAGE: Question = Question::new(
    "DealDamage",
    "have {source} deal 4 damage to you?",
    "If you don't, you discard two cards at random",
    "Take the damage",
    "Discard two",
)
.no_default();

/// "Target player discards two cards at random unless that player has Skullscorch deal 4 damage to them." (CR 701.9b, 608.2d):
/// the target chooses; if they take the damage they discard nothing, otherwise two cards are discarded at random. Nothing
/// happens if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, player, item.object, Purpose::Ask(&TAKE_DAMAGE))? {
        g.damage(item.object, Target::Player(player), 4);
    } else {
        discard_at_random(g, player, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::SKULLSCORCH };
