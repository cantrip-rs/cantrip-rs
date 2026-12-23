use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, vivid};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Discard", "discard your hand?", "If you do, draw a card for each of that spell's colors", "Discard, then draw", "Keep your hand");

/// "Whenever you cast a spell, you may discard your hand. If you do, draw a card for each of that spell's colors" (CR 603.2, 105.2):
/// the spell's colors as this resolves, or as they last were if it has left the stack (CR 608.2h). A colorless spell draws nothing.
fn may_discard_hand_then_draw_for_each_color_of_that_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colors = triggers::colors_of_that_spell(g, item);
    if effects::may_discard_hand(g, item, &ASK)?.is_some() {
        g.draw(item.controller, colors);
    }
    Ok(())
}

/// "When this creature dies, it deals X damage to any target, where X is the number of colors among permanents you control" (CR
/// 120.3, 105.2, 603.10a): X is the colors among the permanents its controller controls as the trigger resolves, and the damage
/// comes from this creature as it last existed on the battlefield (CR 608.2h).
fn dies_deal_colors_among_your_permanents_to_any_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = vivid::count(&*g, item.controller) as u32;
    cantrip_mechanics::damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_about_it),
            may_discard_hand_then_draw_for_each_color_of_that_spell,
            "Whenever you cast a spell, you may discard your hand. If you do, draw a card for each of that spell's colors.",
        ),
        triggered(
            triggers::THIS_DIES,
            dies_deal_colors_among_your_permanents_to_any_target,
            "When this creature dies, it deals X damage to any target, where X is the number of colors among permanents you control.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::MOONVEIL_REGENT
};
