use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const LET_THEM_DRAW: Question = Question::new(
    "Draw",
    "let the attacking player draw a card?",
    "If you do, untap this creature and remove it from combat",
    "Let them draw",
    "Don't",
);

/// "Whenever this creature attacks, defending player may have you draw a card. If they do, untap this creature and remove it from
/// combat." (CR 508.5, 608.2c): the defending player is asked as the ability resolves, and not at all while this ability's
/// controller can't draw a card (CR 121.3a). "If they do" is whether they said yes (CR 118.12), even if no card was there to draw.
fn defender_may_have_you_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defender) = g.defending_player(item.object) else { return Ok(()) };
    if g.cant_draw(item.controller, 1) || !ask_may(g, defender, item.object, Purpose::Ask(&LET_THEM_DRAW))? {
        return Ok(());
    }
    effects::draw(g, item, 1)?;
    instruction(g, |g| {
        g.untap(item.object);
        g.remove_from_combat(item.object);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        defender_may_have_you_draw,
        "Whenever this creature attacks, defending player may have you draw a card. If they do, untap this creature and remove it from combat.",
    )],
    ..oracle::SHAKEDOWN_HEAVY
};
