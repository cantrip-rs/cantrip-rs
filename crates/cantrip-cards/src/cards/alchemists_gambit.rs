use cantrip_api::*;
use cantrip_mechanics::{cleave, delayed};
use cantrip_oracle as oracle;

/// "Take an extra turn after this one. During that turn, damage can't be prevented. [At the beginning of that turn's end step, you lose
/// the game.] Exile Alchemist's Gambit." (CR 500.7, 615.12, 603.7): cast for its cleave cost, the sentence that loses the game is gone
/// (CR 702.148a). A player who takes no extra turn has no "that turn" for the rest to be about.
fn take_an_extra_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let loses = !cleave::cleaved(g, item.object);
    if let Some(turn) = g.add_extra_turn(item.controller) {
        g.end_sentence();
        g.add_player_effect(item.controller, item.object, EffectKind::DamageCantBePrevented, Duration::EndOfExtraTurn(turn));
        if loses {
            g.end_sentence();
            delayed::lose_at_that_end_step(g, item, turn, 0);
        }
    }
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], take_an_extra_turn),
    ways: &[cleave::way(mana("{4}{U}{U}{R}"), "Cleave {4}{U}{U}{R}")],
    delayed: &[delayed::LOSE_AT_THAT_END_STEP],
    ..oracle::ALCHEMISTS_GAMBIT
};
