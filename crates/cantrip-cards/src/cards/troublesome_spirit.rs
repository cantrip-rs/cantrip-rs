use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_oracle as oracle;

/// "At the beginning of your end step, tap all lands you control" (CR 513.1a, 701.26a): every land its controller controls as
/// the ability resolves, each tapped if untapped. Lands the controller does not control are not touched, and a tapped land
/// stays tapped.
fn tap_all_your_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    g.tap_together(&lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_END_STEP, tap_all_your_lands, "At the beginning of your end step, tap all lands you control.")],
    ..oracle::TROUBLESOME_SPIRIT
};
