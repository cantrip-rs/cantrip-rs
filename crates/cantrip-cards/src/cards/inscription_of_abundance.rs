use cantrip_api::*;
use cantrip_mechanics::{effects, fight, greatest_power, targets};
use cantrip_oracle as oracle;

/// "Target player gains X life, where X is the greatest power among creatures they control." (CR 119.3, 608.2h): read as the mode
/// is followed, after the modes before it; no life at all for a negative one (the ruling) or no creature.
fn player_gains_their_greatest_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = greatest_power::among_creatures_you_control(g, player).max(0);
    if x > 0 {
        g.gain_life(player, x);
    }
    Ok(())
}

/// "Choose one. If this spell was kicked, choose any number instead." (CR 700.2, 702.33a, 107.1c): the number of modes is settled as
/// the kicker is announced; each chosen once, with its own targets, followed in printed order (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::plus_one_counters_on_target::<2>, "Put two +1/+1 counters on target creature.").targets(&[targets::CREATURE]),
    mode(player_gains_their_greatest_power, "Target player gains X life, where X is the greatest power among creatures they control.")
        .targets(&[targets::PLAYER]),
    mode(fight::first_target_fights_second, "Target creature you control fights target creature you don't control.")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL]),
])
.when_paid(0, 3);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    kicker: kicker(mana("{2}{G}")),
    ..oracle::INSCRIPTION_OF_ABUNDANCE
};
