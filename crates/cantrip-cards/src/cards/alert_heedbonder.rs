use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "You gain 1 life for each creature you control with vigilance" (CR 119.3, 702.20): counted as the ability resolves, over the
/// creatures its controller controls with vigilance at that time.
fn gain_one_life_for_each_vigilant_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.keywords.has(Keyword::Vigilance)
        })
        .count();
    g.gain_life(item.controller, count as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        gain_one_life_for_each_vigilant_creature,
        "At the beginning of your end step, you gain 1 life for each creature you control with vigilance.",
    )],
    ..oracle::ALERT_HEEDBONDER
};
