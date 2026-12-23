use cantrip_api::*;
use cantrip_mechanics::triggers::{INSTANT_OR_SORCERY_YOU_CAST, THIS_ATTACKS};
use cantrip_mechanics::{copy, pump, targets};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value"
/// (CR 603.2, 611.2a, 202.3): X is read as the trigger resolves, from the spell as it last was on the stack if it has left
/// (CR 608.2h), and the effect does nothing once this creature has left the battlefield (CR 400.7).
fn this_gets_plus_x_for_that_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = g.mana_value(spell) as i32;
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            INSTANT_OR_SORCERY_YOU_CAST,
            this_gets_plus_x_for_that_spell,
            "Whenever you cast an instant or sorcery spell, this creature gets +X/+0 until end of turn, where X is that spell's mana value.",
        ),
        triggered(
            THIS_ATTACKS,
            copy::exile_first_target_and_may_cast_a_copy_without_paying,
            "Whenever this creature attacks, exile up to one target instant or sorcery card from your graveyard and copy it. You may cast the copy without paying its mana cost.",
        )
        .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD.optional()]),
    ],
    ..oracle::RENEGADE_BULL
};
