use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "Whenever this creature attacks or blocks, flip a coin at end of combat. If you lose the flip, an opponent gains control of this creature.";

/// The delayed trigger's coin (CR 603.7a). The player who lost the flip says which opponent gains control of it, for good
/// (CR 608.2d, 611.2a).
fn flip_to_keep_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(efreet) = item.subject.object() else { return Ok(()) };
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if !won {
        let opponents = g.state().opponents(item.controller).collect();
        if let Some(opponent) = choose::player_about(g, item.controller, item.object, opponents, "GainControlOf", efreet)? {
            g.gain_control(item.object, efreet, opponent, Duration::Indefinite);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS_OR_BLOCKS, delayed::at_end_of_combat_about_this, TEXT)],
    delayed: &[delayed_trigger(flip_to_keep_it, TEXT)],
    ..oracle::FICKLE_EFREET
};
