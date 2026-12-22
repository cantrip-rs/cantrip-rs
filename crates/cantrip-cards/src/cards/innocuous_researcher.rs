use cantrip_api::*;
use cantrip_mechanics::{effects, parley, tokens, triggers};
use cantrip_oracle as oracle;

const UNTAP: Question = Question::new(
    "UntapLands",
    "untap all lands you control?",
    "If you do, you can't cast spells until your next turn",
    "Untap all lands",
    "Don't untap",
);

/// "Each player reveals the top card of their library. For each nonland card revealed this way, you investigate. Then each player
/// draws a card" (CR 701.16a): one investigation after another.
fn parley_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..parley::reveal_counting_nonland(g) {
        tokens::investigate(g, item.controller)?;
    }
    effects::each_player_draws_a_card(g, item)
}

/// "At the beginning of your end step, you may untap all lands you control. If you do, you can't cast spells until your next
/// turn": the untap is the player's choice (CR 603.5), and the restriction lasts until their next turn (CR 611.2a).
fn end_step_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&UNTAP))? {
        return Ok(());
    }
    effects::untap_all_lands_you_control(g, item)?;
    g.add_player_effect(you, item.object, EffectKind::CantCastSpellsFrom(you, CastZones::ALL), Duration::UntilNextTurnOf(you));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            parley_investigate,
            "Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you investigate. Then each player draws a card.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            end_step_untap,
            "At the beginning of your end step, you may untap all lands you control. If you do, you can't cast spells until your next turn.",
        ),
    ],
    ..oracle::INNOCUOUS_RESEARCHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
