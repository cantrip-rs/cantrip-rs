use cantrip_api::*;
use cantrip_mechanics::{damage_target, discard_chosen, effects, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Nicol Bolas deals 7 damage to target player or planeswalker. That player or that planeswalker's controller discards seven
/// cards, then sacrifices seven permanents of their choice" (CR 120.3, 701.9b, 701.21a): the discard and the sacrifice happen
/// whether or not the damage was dealt (the ruling), and the planeswalker's controller is read before the damage can move it.
fn minus_nine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = match targets::object(g, item, 0) {
        Some(planeswalker) => g.controller(planeswalker),
        None => match targets::player(g, item, 0) {
            Some(player) => player,
            None => return Ok(()),
        },
    };
    damage_target(g, item, 0, 7);
    g.end_sentence();
    discard_chosen(g, player, item.object, 7)?;
    sacrifice_chosen(g, player, item.object, 7, |_| true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(3), effects::destroy_first_target, "+3: Destroy target noncreature permanent.").targets(&[targets::NONCREATURE_PERMANENT]),
        ability(loyalty(-2), effects::gain_control_of_target, "\u{2212}2: Gain control of target creature.").targets(&[targets::CREATURE]),
        ability(
            loyalty(-9),
            minus_nine,
            "\u{2212}9: Nicol Bolas deals 7 damage to target player or planeswalker. That player or that planeswalker's controller discards seven cards, then sacrifices seven permanents of their choice.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::NICOL_BOLAS_PLANESWALKER
};
