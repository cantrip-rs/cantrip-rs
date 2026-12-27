use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Untap all creatures and gain control of them until end of turn. They gain haste until end of turn." (CR 613.1b, 611.2a, 611.2c,
/// 702.10): the creatures on the battlefield as the spell resolves, whoever controls them, your own among them. They are untapped
/// first, while their old controllers still control them, and change hands all at once, in the same instruction (CR 608.2c, 603.2c).
/// A creature that comes in later is not affected.
fn take_all_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    instruction(g, |g| {
        g.untap_together(&creatures);
        g.gain_control_of_all(item.object, &creatures, item.controller, Duration::EndOfTurn);
    });
    g.end_sentence();
    effects::each_gains_haste_until_end_of_turn(g, item, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], take_all_creatures), ..oracle::INSURRECTION };
