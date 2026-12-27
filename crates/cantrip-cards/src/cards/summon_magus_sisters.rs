use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Defense! - Put a shield counter on target creature. You gain 3 life." (CR 122.1c, 119.3).
fn shield_and_gain_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::put_counters_on_target::<{ CounterKind::Shield as usize }, 1>(g, item)?;
    g.end_sentence();
    effects::gain_life(g, item, 3)
}

/// "Choose one at random" (CR 603.3c, 700.2b): the game picks the mode as the chapter ability is put on the stack, among those
/// that have a legal target, and the targets are chosen after. A `[Dice]` face of 1 to 3 gives Combine Powers, Defense and Fight.
static MODES: ModalDef = modes(&[
    mode(effects::plus_one_counters_on_target::<3>, "Combine Powers! \u{2014} Put three +1/+1 counters on target creature.").targets(&[targets::CREATURE]),
    mode(shield_and_gain_3, "Defense! \u{2014} Put a shield counter on target creature. You gain 3 life.").targets(&[targets::CREATURE]),
    mode(fight::this_fights_first_target, "Fight! \u{2014} This creature fights up to one target creature an opponent controls.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS.optional()]),
])
.chosen_at_random();

const TEXT: &str = "I, II, III \u{2014} Choose one at random \u{2014}\n\u{2022} Combine Powers! \u{2014} Put three +1/+1 counters on target creature.\n\u{2022} Defense! \u{2014} Put a shield counter on target creature. You gain 3 life.\n\u{2022} Fight! \u{2014} This creature fights up to one target creature an opponent controls.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, no_effect, TEXT).modal(&MODES),
        chapter(2, no_effect, TEXT).modal(&MODES),
        chapter(3, no_effect, TEXT).modal(&MODES),
    ],
    ..oracle::SUMMON_MAGUS_SISTERS
};
