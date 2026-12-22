use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, history};
use cantrip_oracle as oracle;

/// "Paradox \u{2014} Impending Flux deals X damage to each opponent and each creature they control, where X is 1 plus the number of
/// spells you've cast from anywhere other than your hand this turn." X is read as the spell resolves; a foretold Impending Flux
/// cast from exile counts itself (CR 601.2a, 608.2h). Foretell {1}{R}{R} (CR 702.143a).
fn impending_flux(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = 1 + history::spells_cast_this_turn_from_outside_your_hand(g, item.controller) as u32;
    effects::damage_each_opponent_and_each_creature_they_control(g, item, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], impending_flux),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{R}{R}")),
    ..oracle::IMPENDING_FLUX
};
