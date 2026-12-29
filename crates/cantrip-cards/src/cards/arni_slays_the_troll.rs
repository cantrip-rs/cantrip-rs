use cantrip_api::*;
use cantrip_mechanics::{effects, fight, greatest_power, targets};
use cantrip_oracle as oracle;

/// II: "Add {R}. Put two +1/+1 counters on up to one target creature you control." (CR 106.1, 122.1a): with no target chosen the
/// {R} is still added; with a chosen target illegal the chapter does not resolve at all (CR 608.2b, ruling 2021-02-05).
fn ii_add_r_and_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 1);
    g.end_sentence();
    effects::plus_one_counters_on_target::<2>(g, item)
}

/// III: "You gain life equal to the greatest power among creatures you control" (CR 119.3, 608.2h): read as the chapter resolves; with
/// no creature, or only ones of negative power, the amount is 0 (CR 107.1b).
fn gain_the_greatest_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = greatest_power::among_creatures_you_control(g, item.controller);
    g.gain_life(item.controller, greatest.max(0));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // I: "Target creature you control fights up to one target creature you don't control." (CR 701.14a, 608.2b): with the
        // second target not chosen nothing fights; if either chosen target is illegal, neither fights (CR 701.14b).
        chapter(1, fight::first_target_fights_second, "I \u{2014} Target creature you control fights up to one target creature you don't control.")
            .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL.optional()]),
        chapter(2, ii_add_r_and_counters, "II \u{2014} Add {R}. Put two +1/+1 counters on up to one target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL.optional()]),
        chapter(3, gain_the_greatest_power, "III \u{2014} You gain life equal to the greatest power among creatures you control."),
    ],
    ..oracle::ARNI_SLAYS_THE_TROLL
};
