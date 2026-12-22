use cantrip_api::*;
use cantrip_mechanics::{effects, jump_start, targets};
use cantrip_oracle as oracle;

const TAKE_DAMAGE: Question = Question::new(
    "TakeDamage",
    "have {subject} deal 4 damage to you?",
    "If you don't, its controller draws three cards",
    "Take 4 damage",
    "Let them draw three cards",
);

/// "Target opponent may have Risk Factor deal 4 damage to them. If that player doesn't, you draw three cards." (CR 608.2d, 118.12)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, opponent, item.object, Purpose::Ask(&TAKE_DAMAGE))? {
        g.damage(item.object, Target::Player(opponent), 4);
        Ok(())
    } else {
        effects::draw(g, item, 3)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    exile_casts: &[jump_start::CAST],
    granted_replacements: &[jump_start::EXILED_AS_IT_LEAVES_THE_STACK],
    ..oracle::RISK_FACTOR
};
