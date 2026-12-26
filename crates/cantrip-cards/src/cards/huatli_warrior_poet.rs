use cantrip_api::*;
use cantrip_mechanics::{damage_divided, greatest_power, history, targets, tokens};
use cantrip_oracle as oracle;

/// "You gain life equal to the greatest power among creatures you control" (CR 119.3, 608.2h): read as the ability resolves. With no
/// creature, or only ones of negative power, the amount is 0 (CR 107.1b).
fn gain_the_greatest_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = greatest_power::among_creatures_you_control(g, item.controller);
    g.gain_life(item.controller, greatest.max(0));
    Ok(())
}

/// The X announced with the ability is what is divided (CR 601.2d, 602.2b).
fn the_announced_x(_: &dyn Query, _: &Asker, x: u32) -> u32 {
    x
}

/// "Huatli deals X damage divided as you choose among any number of target creatures. Creatures dealt damage this way can't block
/// this turn" (CR 601.2d, 611.2c): only a creature actually dealt damage is kept from blocking, not one whose damage was
/// prevented.
fn divide_x_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    damage_divided(g, item);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    instruction(g, |g| {
        for creature in dealt {
            g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), gain_the_greatest_power, "+2: You gain life equal to the greatest power among creatures you control."),
        ability(loyalty(0), tokens::create_a_green_dinosaur_trample, "0: Create a 3/3 green Dinosaur creature token with trample."),
        ability(
            loyalty_minus_x(),
            divide_x_damage,
            "\u{2212}X: Huatli deals X damage divided as you choose among any number of target creatures. Creatures dealt damage this way can't block this turn.",
        )
        .targets(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)])
        .divide(Divide { total: TargetSpec::COUNTED, reads: Some(the_announced_x) }),
    ],
    ..oracle::HUATLI_WARRIOR_POET
};

pub static EXTRA: &[&CardDef] = &[&tokens::GREEN_DINOSAUR_TRAMPLE];
