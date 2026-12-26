use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, effects, haste_until_end_of_turn, targets};
use cantrip_oracle as oracle;

/// "−2: Rowan deals 1 damage to each of up to two target creatures. Those creatures can't block this turn." (CR 120.2, 509.1b):
/// neither can block even if the damage was prevented (the ruling).
fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 1);
    g.end_sentence();
    effects::each_target_cant_block_this_turn(g, item)
}

/// "−9: Gain control of all creatures until end of turn. Untap them. They gain haste until end of turn." (CR 611.2c, 701.26b):
/// every creature on the battlefield as this resolves, your own included (the ruling), and none that enters later.
fn minus_nine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    g.gain_control_of_all(item.object, &creatures, item.controller, Duration::EndOfTurn);
    g.end_sentence();
    g.untap_together(&creatures);
    g.end_sentence();
    instruction(g, |g| {
        for &creature in &creatures {
            haste_until_end_of_turn(g, item.object, creature);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::target_creature_gets_and_gains_first_strike::<3, 0>, "+1: Up to one target creature gets +3/+0 and gains first strike until end of turn.")
            .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-2), minus_two, "\u{2212}2: Rowan deals 1 damage to each of up to two target creatures. Those creatures can't block this turn.")
            .targets(&[targets::CREATURE.between(0, 2)]),
        ability(loyalty(-9), minus_nine, "\u{2212}9: Gain control of all creatures until end of turn. Untap them. They gain haste until end of turn."),
    ],
    ..oracle::ROWAN_FEARLESS_SPARKMAGE
};
