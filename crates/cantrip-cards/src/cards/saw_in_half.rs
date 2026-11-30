use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Half of `n`, rounded up (CR 107.1a: "Round up each time"): 3 is 2, -3 is -1.
fn half_rounded_up(n: i32) -> i32 {
    (n + 1).div_euclid(2)
}

/// "Destroy target creature. If that creature dies this way, its controller creates two tokens that are copies of that
/// creature, except their power is half that creature's power and their toughness is half that creature's toughness. Round
/// up each time." (CR 701.8a, 700.4, 608.2h, 707.2, 707.9b, 707.9d, 701.7a).
///
/// It died only if the destruction put it into a graveyard (CR 700.4): one that was indestructible, regenerated or sent
/// elsewhere instead makes nothing (the rulings). Everything else is read of the creature as it last existed on the
/// battlefield (CR 608.2h): its controller then; its copiable values - its printed text, a copy effect's or a token's
/// values, never counters or other effects (CR 707.2); and its power and toughness with every effect and counter (the
/// rulings), halved into the tokens' copiable values (CR 707.9b), so a characteristic-defining ability setting them is not
/// copied (CR 707.9d). The two tokens are created together, one event (CR 701.7a).
fn destroy_and_copy_in_halves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let destroyed = g.destroy_all(&[creature]);
    g.end_sentence();
    if effects::put_into_a_graveyard(g, &destroyed).is_empty() {
        return Ok(());
    }
    let last = g.chars(creature);
    let power = half_rounded_up(last.power.unwrap_or(0));
    let toughness = half_rounded_up(last.toughness.unwrap_or(0));
    let values = g.copiable_values(creature).sized(power, toughness);
    let controller = g.controller(creature);
    g.create_token_copies_of(values, controller, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], destroy_and_copy_in_halves), ..oracle::SAW_IN_HALF };
