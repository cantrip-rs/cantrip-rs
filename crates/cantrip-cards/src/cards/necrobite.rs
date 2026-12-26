use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Target creature gains deathtouch until end of turn. Regenerate it." (CR 611.2a, 701.19a): the deathtouch, then the
/// shield, for the one target.
fn target_creature_gains_deathtouch_and_regenerates(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>(g, item)?;
    g.end_sentence();
    regenerate::target(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], target_creature_gains_deathtouch_and_regenerates),
    ..oracle::NECROBITE
};
