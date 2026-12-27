use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Gain control of target creature with mana value X or less. If X is 5 or more, create a token that's a copy of that creature."
/// (CR 611.2a, 613.1b, 707.2, 111.1).
fn twilight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::Indefinite);
    g.end_sentence();
    if item.x >= 5 {
        g.create_token_copies(creature, item.controller, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_MANA_VALUE_X_OR_LESS], twilight),
    // X is announced before the target is chosen (CR 601.2b-c).
    late_targets: true,
    ..oracle::BLUE_SUNS_TWILIGHT
};
