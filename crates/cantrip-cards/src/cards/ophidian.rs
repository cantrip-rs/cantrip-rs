use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

static DRAW: Question =
    Question::new("Draw", "draw a card?", "If you do, this creature assigns no combat damage this turn", "Draw", "Don't draw");

/// "Whenever this creature attacks and isn't blocked, you may draw a card. If you do, this creature assigns no combat damage
/// this turn." (CR 509.1h, 603.2, 608.2c): one "may" for the draw; a yes adds the no-damage effect to this creature until end of
/// turn, a no leaves combat damage as usual.
fn draw_then_assigns_no_combat_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_draw(g, item.controller, item.object, 1, &DRAW)? {
        instruction(g, |g| {
            g.add_effect(item.object, item.object, EffectKind::NoCombatDamageAssignment, Duration::EndOfTurn);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
        draw_then_assigns_no_combat_damage,
        "Whenever this creature attacks and isn't blocked, you may draw a card. If you do, this creature assigns no combat damage this turn.",
    )],
    ..oracle::OPHIDIAN
};
